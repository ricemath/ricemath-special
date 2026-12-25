# Replays the repository's Bessel real-order and zero tables (read in place) through the R functions.
data_file <- function(...) file.path(Sys.getenv("RICEMATH_SPECIAL_DATA"), ...)

table_rows <- function(path) {
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function\t")]
  strsplit(lines, "\t", fixed = TRUE)
}

raised <- function(code) tryCatch({
  code
  NULL
}, ricemath_error = function(e) e)

test_that("Given the J and Y table, when called, then answers match and refusals are R errors", {
  answered <- 0L
  refused <- 0L
  for (row in table_rows(data_file("bessel_real", "jy.tsv"))) {
    if (row[[1]] == "bessel_jy_nu") next
    nu <- as.numeric(row[[2]])
    x <- as.numeric(row[[3]])
    want <- suppressWarnings(as.numeric(row[[if (row[[1]] == "bessel_j_nu") 4 else 5]]))
    f <- getExportedValue("ricemathspecial", paste0("rm_", row[[1]]))
    got <- raised(f(nu, x))
    if (is.null(got) || !inherits(got, "ricemath_error")) {
      got <- f(nu, x)
      if (!is.na(want)) {
        expect_true(abs(got - want) <= 1e-13 * abs(want) + 1e-14, info = paste(row, collapse = " "))
        answered <- answered + 1L
      }
    } else {
      refused <- refused + 1L
    }
  }
  expect_gt(answered, 450L)
  expect_gt(refused, 100L)
})

test_that("Given the zero table, when called, then each zero is within 4 ulp", {
  for (row in table_rows(data_file("bessel_zeros", "zeros.tsv"))) {
    if (row[[1]] == "bessel_j_zeros") next
    f <- getExportedValue("ricemathspecial", paste0("rm_", row[[1]]))
    want <- as.numeric(row[[4]])
    got <- f(as.numeric(row[[2]]), as.numeric(row[[3]]))
    expect_true(abs(got - want) <= 4 * .Machine$double.eps * want, info = paste(row, collapse = " "))
  }
})

test_that("Given a function that is not supported, when called, then an R error carries the text", {
  e <- raised(rm_bessel_j_nu(-0.5, 0))
  expect_s3_class(e, "ricemath_no_value")
  expect_match(conditionMessage(e), "not supported")
  expect_s3_class(raised(rm_bessel_i_nu(NaN, 1)), "ricemath_invalid_input")
  expect_s3_class(raised(rm_bessel_j_zero(101, 1)), "ricemath_invalid_input")
  expect_equal(rm_bessel_j_zero(0, 1), 2.404825557695773)
})
