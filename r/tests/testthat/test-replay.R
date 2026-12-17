# Replays the repository's own test cases through the R functions.
# The gate sets the variables; the result files come from the wasm crate example fixture_results.

need <- function(variable) {
  path <- Sys.getenv(variable)
  if (!nzchar(path)) stop(variable, " must name a path")
  path
}

from_hex <- function(hex) {
  bytes <- as.raw(strtoi(substring(hex, seq(15, 1, -2), seq(16, 2, -2)), 16L))
  readBin(bytes, "double", size = 8L, endian = "little")
}

to_hex <- function(x) paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")

call_r <- function(name, single, args) {
  f <- getExportedValue("ricemathspecial", paste0("rm_", name, if (single) "_f32"))
  tryCatch(list(value = do.call(f, as.list(args)), error = NULL),
           ricemath_error = function(e) list(value = NULL, error = e))
}

read_results <- function(variable) {
  lines <- readLines(need(variable))
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  stopifnot(identical(lines[[length(lines)]], paste("END", length(rows))))
  rows
}

# NULL when the R result has the same bits or the same error, else a line that names the case.
compare <- function(row) {
  single <- row[[2]] == "f32"
  args <- vapply(strsplit(row[[5]], ",", fixed = TRUE)[[1]], from_hex, 0, USE.NAMES = FALSE)
  got <- call_r(row[[3]], single, args)
  code <- as.integer(row[[6]])
  same <- if (code == 0L) {
    is.null(got$error) && identical(to_hex(got$value), row[[7]])
  } else {
    kind <- c("invalid_input", "no_value", "no_convergence")[[code %% 256L]]
    !is.null(got$error) && identical(got$error$code, code) &&
      inherits(got$error, paste0("ricemath_", kind)) &&
      (code %% 256L != 1L || identical(got$error$field, if (row[[8]] == "-") "" else row[[8]]))
  }
  if (!same) paste(row[[2]], row[[3]], row[[4]])
}

replayed <- c(read_results("RICEMATH_SPECIAL_RESULTS"), read_results("RICEMATH_SPECIAL_EXTRA"))

struve_rows <- function(file, single) {
  path <- file.path(need("RICEMATH_SPECIAL_DATA"), "struve", file)
  table <- read.delim(path, comment.char = "#", colClasses = "character")
  table$single <- rep(single, nrow(table))
  table
}
struve <- rbind(struve_rows("struve.tsv", FALSE), struve_rows("struve_f32.tsv", TRUE))

test_that("Given each replayed case, when called from R, then the result equals the C result", {
  expect_gt(length(replayed), 7000)
  failures <- unlist(lapply(replayed, compare))
  expect_identical(length(failures), 0L, info = paste(head(failures, 10), collapse = "\n"))
})

test_that("Given each Struve case, when called from R, then the result is within its bound", {
  expect_gt(nrow(struve), 0)
  failures <- character(0)
  for (i in seq_len(nrow(struve))) {
    row <- struve[i, ]
    got <- call_r(row$function., row$single, as.numeric(row$a1))
    ok <- if (row$error == "-") {
      eps <- if (row$single) 2^-23 else 2^-52
      bound <- as.numeric(row$k) * eps * as.numeric(row$scale)
      is.null(got$error) && abs(got$value - as.numeric(row$o)) <= bound
    } else {
      !is.null(got$error)
    }
    if (!ok) failures <- c(failures, paste(row$function., row$a1, row$single))
  }
  expect_identical(failures, character(0))
})

test_that("Given the header, when the package is loaded, then each function is called by the cases", {
  header <- readLines(need("RICEMATH_SPECIAL_HEADER"))
  pattern <- "^int32_t rm_special_(\\w+)\\(.*\\*out, rm_special_error_detail.*"
  declared <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  exported <- setdiff(getNamespaceExports("ricemathspecial"), "rm_version")
  expect_setequal(exported, paste0("rm_", declared))
  seen <- c(
    vapply(replayed, function(row) paste0("rm_", row[[3]], if (row[[2]] == "f32") "_f32" else ""), ""),
    paste0("rm_", struve$function., ifelse(struve$single, "_f32", ""))
  )
  expect_identical(setdiff(exported, seen), character(0))
})
