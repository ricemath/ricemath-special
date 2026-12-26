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

# Bulk statistics (BULK-4 rows): the numbers come from the C library; each part is checked
# against a second pass over the stored results of the plain call.

stats_x <- function(n) {
  x <- seq_len(n) * 0.004 - 2
  x[(seq_len(n) - 1L) %% 7L == 3L] <- NaN
  x
}

test_that("Given the rows of BULK-4, when statistics are asked for, then the fields equal a second pass over the plain results", {
  x <- stats_x(500L)
  plain <- rm_call_array("erf", x)
  good <- plain$value[plain$status == 0L]
  s <- rm_bulk_stats(limits = c(0, 0.5), histogram = c(-1, 1, 8))
  out <- rm_call_array("erf", x, stats = s)
  expect_identical(out$value, plain$value)
  expect_identical(out$status, plain$status)
  sm <- out$stats$summary
  expect_equal(sm$count, length(good))
  expect_equal(sm$failed, sum(plain$status != 0L))
  expect_equal(sm$mean, mean(good), tolerance = 1e-13)
  expect_equal(sm$std_dev, sd(good), tolerance = 1e-12)
  expect_equal(sm$min, min(good))
  expect_equal(sm$max, max(good))
  expect_equal(plain$value[sm$min_row + 1], sm$min)
  expect_equal(out$stats$limits[, "below"], c(sum(good < 0), sum(good < 0.5)))
  expect_equal(out$stats$limits[, "at_or_above"], c(sum(good >= 0), sum(good >= 0.5)))
  h <- out$stats$histogram
  expect_equal(sum(h$counts) + h$below + h$above, length(good))
  expect_equal(h$below, sum(good < -1))
})

test_that("Given no statistics argument, when rm_call_array runs, then the result has only value and status", {
  out <- rm_call_array("erf", c(0, 1))
  expect_identical(names(out), c("value", "status"))
})

test_that("Given two chunks, when their statistics are merged, then the result equals the statistics of the joined data", {
  x <- stats_x(300L)
  mk <- function() rm_bulk_stats(limits = 0.25, histogram = c(-1, 1, 5))
  whole <- rm_call_array("erf", x, stats = mk(), values = FALSE)$stats
  a <- rm_call_array("erf", x[1:120], stats = mk(), values = FALSE)$stats
  b <- rm_call_array("erf", x[121:300], stats = mk(), first_row = 120, values = FALSE)$stats
  joined <- rm_bulk_stats_merge(a, b)
  expect_equal(joined$summary$count, whole$summary$count)
  expect_equal(joined$summary$failed, whole$summary$failed)
  expect_equal(joined$summary$mean, whole$summary$mean, tolerance = 1e-13)
  expect_equal(joined$summary$min_row, whole$summary$min_row)
  expect_equal(joined$limits, whole$limits)
  expect_equal(joined$histogram$counts, whole$histogram$counts)
  # Continuing a call with the earlier object gives the same as one call.
  cont <- rm_call_array("erf", x[121:300], stats = a, first_row = 120, values = FALSE)$stats
  expect_equal(cont$histogram$counts, whole$histogram$counts)
  expect_error(rm_bulk_stats_merge(a, rm_bulk_stats(summary = FALSE)))
})

test_that("Given group numbers, when statistics are asked for, then each group has its own summary", {
  x <- c(0.1, 0.2, 0.3, 0.4, 0.5, 0.6)
  ids <- c(0L, 1L, 0L, 1L, 0L, 1L)
  out <- rm_call_array("erf", x, stats = rm_bulk_stats(summary = FALSE, groups = ids))
  expect_length(out$stats$groups, 2L)
  expect_equal(out$stats$groups[[1L]]$count, 3)
  expect_equal(out$stats$groups[[1L]]$mean, mean(vapply(x[c(1, 3, 5)], rm_erf, numeric(1L))), tolerance = 1e-14)
  expect_error(rm_bulk_stats(histogram = c(1, 0, 4)))
})
