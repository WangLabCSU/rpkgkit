use extendr_api::prelude::*;
use extendr_api::Result;
use extendr_ffi as ffi;
use ffi::{R_xlen_t, SEXP, SEXPTYPE};
use std::collections::{HashMap, HashSet};
use std::ffi::CStr;
use std::sync::OnceLock;

// ---------- 基础辅助 ----------

/// 取出符号的打印名。
///
/// # Safety
///
/// `s` 必须是符号（`SYMSXP`）。R 的符号表是全局强引用，符号一旦驻留就不会被
/// 回收，其打印名（CHARSXP）随之存活，因此返回的 `&'static CStr` 不会悬垂。
/// 把非符号传进来会读到非法内存。
unsafe fn sym_name(s: SEXP) -> &'static CStr {
    debug_assert!(ffi::TYPEOF(s) == SEXPTYPE::SYMSXP);
    CStr::from_ptr(ffi::R_CHAR(ffi::PRINTNAME(s)))
}

/// `c` 是全局驻留符号，永不回收，因此可以安全缓存其地址，避免每次调用都查符号表。
static C_SYMBOL: OnceLock<usize> = OnceLock::new();

unsafe fn is_c_call(expr: SEXP) -> bool {
    // `c"c"` 是 NUL 结尾的 C 字符串字面量（Rust 1.77+，当前 MSRV 为 1.85）。
    let c_sym =
        *C_SYMBOL.get_or_init(|| unsafe { ffi::Rf_install(c"c".as_ptr()) as usize }) as SEXP;
    ffi::TYPEOF(expr) == SEXPTYPE::LANGSXP && ffi::CAR(expr) == c_sym
}

fn is_supported_rhs(t: SEXPTYPE) -> bool {
    matches!(
        t,
        SEXPTYPE::VECSXP
            | SEXPTYPE::LGLSXP
            | SEXPTYPE::INTSXP
            | SEXPTYPE::REALSXP
            | SEXPTYPE::CPLXSXP
            | SEXPTYPE::STRSXP
            | SEXPTYPE::RAWSXP
    )
}

/// 检查类型并返回长度
unsafe fn checked_len(x: SEXP) -> Result<R_xlen_t> {
    if !is_supported_rhs(ffi::TYPEOF(x)) {
        return Err(Error::Other("Unsupported rhs type".into()));
    }
    Ok(ffi::Rf_xlength(x))
}

unsafe fn is_collector(arg: SEXP) -> bool {
    if ffi::TYPEOF(arg) != SEXPTYPE::SYMSXP {
        return false;
    }
    let b = sym_name(arg).to_bytes();
    // `..` / `..name` 是收集器；`...` 是 dots，不是收集器。
    b == b".." || (b.len() > 2 && b.starts_with(b"..") && b != b"...")
}

// ---------- 元素提取 ----------

/// 复制 `x[index]` 到一个新的标量对象，语义等价于原子向量的 `x[[index]]`。
unsafe fn scalar_element(x: SEXP, index: R_xlen_t, ty: SEXPTYPE) -> SEXP {
    let out = ffi::Rf_allocVector(ty, 1);
    match ty {
        SEXPTYPE::LGLSXP => *ffi::LOGICAL(out) = *ffi::LOGICAL(x).offset(index),
        SEXPTYPE::INTSXP => *ffi::INTEGER(out) = *ffi::INTEGER(x).offset(index),
        SEXPTYPE::REALSXP => *ffi::REAL(out) = *ffi::REAL(x).offset(index),
        SEXPTYPE::CPLXSXP => *ffi::COMPLEX(out) = *ffi::COMPLEX(x).offset(index),
        SEXPTYPE::STRSXP => ffi::SET_STRING_ELT(out, 0, ffi::STRING_ELT(x, index)),
        SEXPTYPE::RAWSXP => *ffi::RAW(out) = *ffi::RAW(x).offset(index),
        _ => {}
    }
    out
}

/// 返回**未受保护**的 `SEXP`：调用方必须在任何后续分配之前对它调用
/// [`ffi::Rf_protect`]（或保证它已挂在受保护对象上）。
/// `size` 由调用方传入（已用 [`checked_len`] 校验），避免逐个元素重复校验。
unsafe fn get_element(x: SEXP, index: R_xlen_t, size: R_xlen_t) -> Result<SEXP> {
    if index < 0 || index >= size {
        return Err(Error::Other(format!(
            "Cannot unpack element {} from an object of length {}",
            index + 1,
            size
        )));
    }
    let ty = ffi::TYPEOF(x);
    match ty {
        // 元素由 `x` 持有，而 `x` 在调用期间受保护，无需再 protect。
        SEXPTYPE::VECSXP => Ok(ffi::VECTOR_ELT(x, index)),
        // 原子向量需要新建标量；从 `scalar_element` 返回后到调用方 protect 之间没有分配。
        SEXPTYPE::LGLSXP
        | SEXPTYPE::INTSXP
        | SEXPTYPE::REALSXP
        | SEXPTYPE::CPLXSXP
        | SEXPTYPE::STRSXP
        | SEXPTYPE::RAWSXP => Ok(scalar_element(x, index, ty)),
        _ => Err(Error::Other("Unsupported rhs type".into())),
    }
}

/// 「名字 -> RHS 位置」索引，供同一次 `c(...)` 里的多个具名目标复用。
type NameIndex<'a> = HashMap<&'a [u8], R_xlen_t>;

/// 一次扫描 `x` 的 names，只为本次出现的具名目标记录位置，把
/// O(目标数 × 列数) 的重复扫描降为 O(列数 + 目标数)，内存为 O(目标数)。
///
/// 重复名字保留**第一个**匹配，与原线性扫描语义一致。
///
/// # Safety
///
/// 返回的键借用了 `x` 的 names 向量里 CHARSXP 的数据，调用方必须保证索引的
/// 生命周期不超过 `x` 的生命周期（当前只在 `unpack_call` 内部使用）。
unsafe fn resolve_named_positions<'a>(
    x: SEXP,
    size: R_xlen_t,
    tags: &[SEXP],
) -> Option<NameIndex<'a>> {
    let names = ffi::Rf_getAttrib(x, ffi::R_NamesSymbol);
    if ffi::TYPEOF(names) != SEXPTYPE::STRSXP {
        return None;
    }
    let wanted: HashSet<&[u8]> = tags.iter().map(|&t| sym_name(t).to_bytes()).collect();
    let mut positions: NameIndex<'a> = HashMap::with_capacity(wanted.len());
    for i in 0..size {
        let ch = ffi::STRING_ELT(names, i);
        if ch == ffi::R_NaString {
            continue;
        }
        let cs: &'a CStr = CStr::from_ptr(ffi::R_CHAR(ch));
        let bytes = cs.to_bytes();
        if wanted.contains(bytes) {
            positions.entry(bytes).or_insert(i);
        }
    }
    Some(positions)
}

unsafe fn get_named_element(
    x: SEXP,
    name: SEXP,
    size: R_xlen_t,
    index: Option<&NameIndex<'_>>,
) -> Result<SEXP> {
    let want = sym_name(name);
    if let Some(index) = index {
        return match index.get(want.to_bytes()) {
            Some(&i) => get_element(x, i, size),
            None => Err(Error::Other(format!(
                "Named element '{}' was not found",
                want.to_string_lossy()
            ))),
        };
    }

    let names = ffi::Rf_getAttrib(x, ffi::R_NamesSymbol);
    if ffi::TYPEOF(names) != SEXPTYPE::STRSXP {
        return Err(Error::Other(format!(
            "Cannot unpack named element '{}' from an unnamed object",
            want.to_string_lossy()
        )));
    }
    for i in 0..size {
        let ch = ffi::STRING_ELT(names, i);
        if ch != ffi::R_NaString && CStr::from_ptr(ffi::R_CHAR(ch)) == want {
            return get_element(x, i, size);
        }
    }
    Err(Error::Other(format!(
        "Named element '{}' was not found",
        want.to_string_lossy()
    )))
}

/// 拷贝 `n` 个元素。`n == 0` 时直接返回：空向量的数据指针不保证可解引用，
/// 而 `copy_nonoverlapping` 要求两个指针都合法。
unsafe fn copy_slice<T>(src: *const T, dst: *mut T, n: usize) {
    if n > 0 {
        std::ptr::copy_nonoverlapping(src, dst, n);
    }
}

/// 返回**未受保护**的 `SEXP`，调用方需在后续分配前 protect 它。
/// `size` 由调用方传入（已用 [`checked_len`] 校验）。
unsafe fn collect_elements(
    x: SEXP,
    start: R_xlen_t,
    length: R_xlen_t,
    size: R_xlen_t,
) -> Result<SEXP> {
    if start < 0 || length < 0 || start > size || length > size - start {
        return Err(Error::Other("Invalid collector range".into()));
    }
    // 收集器恰好覆盖整个对象时无需复制：直接复用原对象，names 也一并保留。
    if start == 0 && length == size {
        return Ok(x);
    }

    let ty = ffi::TYPEOF(x);
    let out = ffi::Rf_allocVector(ty, length);
    // 用 R 的保护栈保护 out，随后分配 names 时不会被 GC 回收。
    ffi::Rf_protect(out);
    let (s, n) = (start, length as usize);

    match ty {
        SEXPTYPE::VECSXP => {
            for i in 0..length {
                ffi::SET_VECTOR_ELT(out, i, ffi::VECTOR_ELT(x, start + i));
            }
        }
        SEXPTYPE::LGLSXP => copy_slice(ffi::LOGICAL(x).offset(s), ffi::LOGICAL(out), n),
        SEXPTYPE::INTSXP => copy_slice(ffi::INTEGER(x).offset(s), ffi::INTEGER(out), n),
        SEXPTYPE::REALSXP => copy_slice(ffi::REAL(x).offset(s), ffi::REAL(out), n),
        SEXPTYPE::CPLXSXP => copy_slice(ffi::COMPLEX(x).offset(s), ffi::COMPLEX(out), n),
        SEXPTYPE::RAWSXP => copy_slice(ffi::RAW(x).offset(s), ffi::RAW(out), n),
        SEXPTYPE::STRSXP => {
            for i in 0..length {
                ffi::SET_STRING_ELT(out, i, ffi::STRING_ELT(x, start + i));
            }
        }
        _ => {
            ffi::Rf_unprotect(1);
            return Err(Error::Other("Unsupported rhs type".into()));
        }
    }

    let names = ffi::Rf_getAttrib(x, ffi::R_NamesSymbol);
    if ffi::TYPEOF(names) == SEXPTYPE::STRSXP {
        let out_names = ffi::Rf_allocVector(SEXPTYPE::STRSXP, length);
        ffi::Rf_protect(out_names);
        for i in 0..length {
            ffi::SET_STRING_ELT(out_names, i, ffi::STRING_ELT(names, start + i));
        }
        ffi::Rf_setAttrib(out, ffi::R_NamesSymbol, out_names);
        ffi::Rf_unprotect(1);
    }
    ffi::Rf_unprotect(1);
    Ok(out)
}

// ---------- 赋值 / 解构 ----------

unsafe fn assign_symbol(target: SEXP, value: SEXP, env: SEXP) -> Result<()> {
    if ffi::TYPEOF(target) != SEXPTYPE::SYMSXP {
        return Err(Error::Other("Invalid destructuring target".into()));
    }
    // `c(a, )` 的空槽位在 R 里是 R_MissingArg（一个空名符号），必须拒绝，
    // 否则会给 `""` 这个变量赋值。
    if target == ffi::R_MissingArg {
        return Err(Error::Other(
            "Empty slot in the left-hand side of the destructuring assignment".into(),
        ));
    }
    let n = sym_name(target).to_bytes();
    if n.is_empty() {
        return Err(Error::Other(
            "Empty slot in the left-hand side of the destructuring assignment".into(),
        ));
    }
    if n == b"." || n == b"_" {
        return Ok(()); // 占位符，跳过
    }
    if n == b"..." {
        return Err(Error::Other(
            "`...` cannot be used as a destructuring target".into(),
        ));
    }
    ffi::Rf_defineVar(target, value, env);
    Ok(())
}

unsafe fn unpack_target(target: SEXP, value: SEXP, env: SEXP) -> Result<()> {
    if ffi::TYPEOF(target) == SEXPTYPE::SYMSXP {
        assign_symbol(target, value, env)
    } else if is_c_call(target) {
        unpack_call(target, value, env)
    } else {
        Err(Error::Other("Invalid destructuring target".into()))
    }
}

unsafe fn unpack_call(target: SEXP, value: SEXP, env: SEXP) -> Result<()> {
    let nil = ffi::R_NilValue;
    let size = checked_len(value)?;

    // 第一遍：定位收集器，统计其后的位置参数个数、位置目标个数与具名目标个数。
    // 具名目标（`c(cyl =)`）按名字取值，不占用位置，因此不能算进位置目标数。
    let mut collector = nil;
    let mut trailing: R_xlen_t = 0;
    let mut targets: R_xlen_t = 0;
    let mut named: R_xlen_t = 0;
    let mut named_tags: Vec<SEXP> = Vec::new();
    let mut node = ffi::CDR(target);
    while node != nil {
        let arg = ffi::CAR(node);
        if ffi::TAG(node) != nil {
            named += 1;
            named_tags.push(ffi::TAG(node));
        } else if is_collector(arg) {
            if collector != nil {
                return Err(Error::Other(
                    "Only one collector is allowed in each c() target".into(),
                ));
            }
            collector = node;
            trailing = 0;
        } else {
            targets += 1;
            if collector != nil {
                trailing += 1;
            }
        }
        node = ffi::CDR(node);
    }

    // 具名目标较多时预解析「名字 -> 位置」，避免每个目标都从头扫描 names。
    let name_index = if named > 1 && (named as usize) * (size as usize) > 4096 {
        resolve_named_positions(value, size, &named_tags)
    } else {
        None
    };

    // 第二遍：实际赋值。每个新对象用完即用 R 保护栈保护，赋值后立即弹出。
    let mut position: R_xlen_t = 0;
    let mut node = ffi::CDR(target);
    while node != nil {
        let arg = ffi::CAR(node);
        let tag = ffi::TAG(node);

        if tag != nil {
            if arg != ffi::R_MissingArg {
                return Err(Error::Other(
                    "Named unpacking targets must omit their right-hand side".into(),
                ));
            }
            let selected = get_named_element(value, tag, size, name_index.as_ref())?;
            ffi::Rf_protect(selected);
            let result = assign_symbol(tag, selected, env);
            ffi::Rf_unprotect(1);
            result?;
        } else if node == collector {
            if position + trailing > size {
                return Err(Error::Other(format!(
                    "Cannot unpack {} trailing elements from an object of length {}",
                    trailing, size
                )));
            }
            let length = size - position - trailing;
            let collected = collect_elements(value, position, length, size)?;
            ffi::Rf_protect(collected);

            let name = sym_name(arg);
            if name.to_bytes() != b".." {
                // 去掉前缀 ".."
                let sym = ffi::Rf_install(name.as_ptr().add(2));
                ffi::Rf_defineVar(sym, collected, env);
            }
            ffi::Rf_unprotect(1);
            position += length;
        } else {
            let selected = get_element(value, position, size)?;
            ffi::Rf_protect(selected);
            let result = unpack_target(arg, selected, env);
            ffi::Rf_unprotect(1);
            result?;
            position += 1;
        }
        node = ffi::CDR(node);
    }

    // 没有收集器、也没有具名目标时左右两侧长度必须一致（同 rlang::`%<-%`），
    // 否则多出的元素会被静默丢弃。含具名目标时右侧是按键取值的容器
    // （如 `c(cyl =, wt =) %<-% mtcars`），长度相等没有意义，不做校验。
    if collector == nil && named == 0 && targets != size {
        return Err(Error::Other(format!(
            "The left- and right-hand sides of the destructuring assignment must be the same length ({} target(s) vs {} element(s))",
            targets, size
        )));
    }

    Ok(())
}

// ---------- 导出 ----------

/// @keywords internal
#[extendr]
fn unpack_assign_rs(lhs: Robj, rhs: Robj, env: Robj) -> Result<()> {
    unsafe {
        if ffi::TYPEOF(lhs.get()) != SEXPTYPE::LANGSXP || !is_c_call(lhs.get()) {
            return Err(Error::Other(
                "The left-hand side of a destructuring assignment must be a call to `c()`".into(),
            ));
        }
        if ffi::TYPEOF(env.get()) != SEXPTYPE::ENVSXP {
            return Err(Error::Other("`env` must be an environment".into()));
        }
        unpack_call(lhs.get(), rhs.get(), env.get())
    }
}

extendr_module! {
    mod implement;
    fn unpack_assign_rs;
}
