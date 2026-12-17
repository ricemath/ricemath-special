raised <- function(code) tryCatch({
  code
  NULL
}, ricemath_error = function(e) e)

test_that("Given rejected input, when a function is called, then an R error is raised", {
  e <- raised(rm_gamma(NaN))
  expect_s3_class(e, "ricemath_invalid_input")
  expect_identical(e$field, "x")
  expect_s3_class(raised(rm_gamma(0)), "ricemath_no_value")
  expect_s3_class(raised(rm_gamma_f32(100)), "ricemath_no_value")
  expect_s3_class(raised(rm_beta(-1, 2)), "ricemath_invalid_input")
  expect_s3_class(raised(rm_erf(NA)), "ricemath_invalid_input")
  # The process is still alive and the next call works.
  expect_equal(rm_gamma(5), 24)
})

test_that("Given an argument that is not one number, when called, then an R error is raised", {
  for (bad in list("1", c(1, 2), numeric(0), NULL, TRUE)) {
    expect_s3_class(raised(rm_gamma(bad)), "ricemath_invalid_input")
  }
  for (bad in list(-1, 1.5, 2^32, NaN, Inf)) {
    expect_s3_class(raised(rm_polygamma(bad, 2)), "ricemath_invalid_input")
    expect_s3_class(raised(rm_expint_en_f32(bad, 2)), "ricemath_invalid_input")
  }
})

test_that("Given the package, when the version is asked, then the C library answers", {
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})
