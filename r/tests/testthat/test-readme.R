test_that("Given the README example, when it runs, then it prints the output of the README", {
  path <- Sys.getenv("RICEMATH_SPECIAL_README")
  expect_true(nzchar(path))
  text <- paste(readLines(path), collapse = "\n")
  block <- function(language) {
    sub(paste0("(?s).*?\n```", language, "\n(.*?)\n```.*"), "\\1", text, perl = TRUE)
  }
  script <- tempfile(fileext = ".R")
  writeLines(block("r"), script)
  output <- capture.output(invisible(source(script, local = new.env())))
  expect_identical(paste(output, collapse = "\n"), block("text"))
})
