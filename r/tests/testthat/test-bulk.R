# The bulk call: one C call for a whole column.

test_that("Given one bad row, when rm_call_array runs, then good rows equal the plain call and the bad row is NA with its code", {
  x <- c(1, 2.5, NaN, 4, 0)
  out <- rm_call_array("ln_gamma", x)
  expect_identical(out$status[[3L]], 1L)
  expect_true(is.na(out$value[[3L]]))
  expect_identical(out$status[[5L]], 2L)
  expect_true(is.na(out$value[[5L]]))
  for (i in c(1L, 2L, 4L)) {
    expect_identical(out$status[[i]], 0L)
    expect_identical(out$value[[i]], rm_ln_gamma(x[[i]]))
  }
})

test_that("Given a data frame column, when rm_call_array runs, then the result has its length", {
  frame <- data.frame(x = c(0, 0.5, 1, 2))
  out <- rm_call_array("erf", frame$x)
  expect_identical(out$status, rep(0L, 4L))
  expect_identical(out$value, vapply(frame$x, rm_erf, numeric(1L)))
})

test_that("Given a constant input, when rm_call_array runs, then a column of length 1 is used for every row", {
  x <- c(0.5, 1, 2, 4)
  out <- rm_call_array("gamma_p", 2.5, x)
  expect_identical(out$status, rep(0L, 4L))
  expect_identical(out$value, vapply(x, function(v) rm_gamma_p(2.5, v), numeric(1L)))
})

test_that("Given a wrong call, when rm_call_array runs, then an R error is raised", {
  expect_error(rm_call_array("no_such_function", 1))
  expect_error(rm_call_array("gamma_p", 1))
  expect_error(rm_call_array("gamma_p", c(1, 2), c(1, 2, 3)))
  expect_error(rm_call_array("erf", "a"))
})
