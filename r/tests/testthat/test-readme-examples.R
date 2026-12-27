test_that("Given every R example of the README, when they run in order in one new environment, then none stops", {
  path <- Sys.getenv("RICEMATH_SPECIAL_README")
  expect_true(nzchar(path))
  expect_true(file.exists(path))
  lines <- readLines(path)
  # Each R example is a fenced block with the language "r". Installation blocks use "sh" and are not run.
  starts <- grep("^```r$", lines)
  expect_true(length(starts) > 0)
  ends <- vapply(starts, function(s) {
    close <- which(grepl("^```$", lines))
    min(close[close > s])
  }, integer(1))
  env <- new.env()
  for (i in seq_along(starts)) {
    body <- lines[(starts[i] + 1L):(ends[i] - 1L)]
    script <- tempfile(fileext = ".R")
    writeLines(body, script)
    # An error in an example stops the test here, and the test fails.
    invisible(capture.output(source(script, local = env)))
  }
})
