message("\033[32m", rep("-", floor(getOption("width") / 2L)), "\033[39m")
message("\033[32mDebug mode\033[39m")
message("\033[32mSystem process ID: ", Sys.getpid(), "\033[39m")
message("\033[32m", rep("-", floor(getOption("width") / 2L)), "\033[39m")

devtools::load_all(".")
# --------------------------------------------------------------------

c(a, b, c) %<-% LETTERS[1:3]
