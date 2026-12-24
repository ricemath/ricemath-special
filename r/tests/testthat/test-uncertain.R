# A small offline measurement class: a nominal value over independent sources with coefficients.
# The package uses only the accessors nominal(), std_dev() and covariance() and the operators.
.sources <- new.env()
meas <- function(nominal, sd) {
  id <- paste0("s", length(ls(.sources)) + 1L)
  assign(id, sd, envir = .sources)
  structure(list(nominal = nominal, terms = setNames(1, id)), class = "mine")
}
.make <- function(nominal, terms) structure(list(nominal = nominal, terms = terms), class = "mine")
nominal <- function(x) x$nominal
std_dev <- function(x) {
  sds <- vapply(names(x$terms), function(id) get(id, envir = .sources), numeric(1L))
  # An invalid (negative) source deviation is passed through, so that the package can reject it.
  if (any(sds < 0)) return(min(sds))
  sqrt(sum((x$terms * sds)^2))
}
covariance <- function(x, y) {
  common <- intersect(names(x$terms), names(y$terms))
  sum(vapply(common, function(id) x$terms[[id]] * y$terms[[id]] * get(id, envir = .sources)^2,
             numeric(1L)))
}
Ops.mine <- function(e1, e2) {
  value <- function(z) if (inherits(z, "mine")) z$nominal else z
  terms <- function(z) if (inherits(z, "mine")) z$terms else numeric(0)
  merge <- function(a, b, sb) {
    all <- union(names(a), names(b))
    vapply(all, function(n) (if (n %in% names(a)) a[[n]] else 0) +
             sb * (if (n %in% names(b)) b[[n]] else 0), numeric(1L))
  }
  switch(.Generic,
    "+" = .make(value(e1) + value(e2), merge(terms(e1), terms(e2), 1)),
    "-" = .make(value(e1) - value(e2), merge(terms(e1), terms(e2), -1)),
    "*" = if (inherits(e1, "mine")) .make(value(e1) * e2, e1$terms * e2) else .make(e1 * value(e2), e2$terms * e1),
    stop("unsupported operator"))
}

raised <- function(code) tryCatch({
  code
  NULL
}, ricemath_error = function(e) e)

test_that("Given plain numbers, when a function runs, then the result is the same plain number", {
  expect_identical(rm_gamma(5), 24)
  expect_false("pyrmathuncertain" %in% loadedNamespaces())
  imports <- read.dcf(system.file("DESCRIPTION", package = "ricemathspecial"))
  expect_false("Imports" %in% colnames(imports))
  expect_s3_class(raised(rm_gamma("1")), "ricemath_invalid_input")
})

test_that("Given measured inputs, when the function runs, then nominal bits and derivative match", {
  x <- meas(0.5, 0.01)
  y <- rm_erf(x)
  expect_s3_class(y, "mine")
  expect_identical(nominal(y), rm_erf(0.5))
  expect_equal(std_dev(y), 2 / sqrt(pi) * exp(-0.25) * 0.01, tolerance = 1e-12)
  z <- rm_beta(meas(2, 0.1), 3)
  expect_identical(nominal(z), rm_beta(2, 3))
  expect_equal(std_dev(z), abs(rm_beta(2, 3) * (digamma(2) - digamma(5))) * 0.1, tolerance = 1e-9)
  expect_s3_class(rm_erf_f32(meas(0.5, 0.01)), "mine")
  data <- Sys.getenv("RICEMATH_SPECIAL_DATA")
  if (nzchar(data)) {
    table <- read.delim(file.path(data, "uncertain_reference.tsv"), comment.char = "#", header = FALSE,
                        col.names = c("f", "x", "value", "derivative"), stringsAsFactors = FALSE)
    rows <- table[table$f == "erf", ]
    expect_gt(nrow(rows), 0L)
    for (i in seq_len(nrow(rows))) {
      r <- rm_erf(meas(as.double(rows$x[[i]]), 1e-3))
      expect_equal(std_dev(r), abs(as.double(rows$derivative[[i]])) * 1e-3, tolerance = 1e-9)
    }
  }
})

test_that("Given one measurement used in two calls, when subtracted, then the derivative is combined", {
  x <- meas(0.5, 0.01)
  expect_equal(std_dev(rm_erf(x) - rm_erf(x)), 0)
  d <- rm_erf(x) - rm_erfc(x)
  expect_equal(std_dev(d), 2 * 2 / sqrt(pi) * exp(-0.25) * 0.01, tolerance = 1e-12)
  a <- meas(2, 0.1)
  b <- a * 2
  expect_s3_class(rm_beta(a, b), "mine")
  # C receives the correlation matrix and rejects an impossible one.
  covariance <- function(x, y) 1
  e <- raised(rm_beta(a, b))
  expect_s3_class(e, "ricemath_invalid_correlation")
  expect_identical(e$field, "correlation")
})

test_that("Given invalid inputs, when called, then the error names std_dev or the input", {
  e <- raised(rm_erf(meas(0.5, -1)))
  expect_s3_class(e, "ricemath_invalid_input")
  expect_identical(e$field, "std_dev")
  e <- raised(rm_gamma_p(meas(-1, 0.1), 2))
  expect_s3_class(e, "ricemath_invalid_input")
  expect_match(conditionMessage(e), "input a")
  expect_s3_class(raised(rm_gamma(meas(0, 0.1))), "ricemath_error")
  expect_s3_class(raised(rm_gamma_sign(meas(2, 0.1))), "ricemath_type_error")
})

test_that("Given an input near a limit, when called, then a near_limit warning names it", {
  w <- tryCatch(rm_erf_inv(meas(0.999999999, 1e-3)), ricemath_near_limit = function(w) w)
  expect_s3_class(w, "ricemath_near_limit")
  expect_identical(w$field, "p")
  suppressWarnings(r <- rm_erf_inv(meas(0.999999999, 1e-3)))
  expect_identical(nominal(r), rm_erf_inv(0.999999999))
})

test_that("Given a count or an order with a measured input, when called, then the order stays plain", {
  r <- rm_binomial_cdf(2, 5, meas(0.4, 0.01))
  expect_identical(nominal(r), rm_binomial_cdf(2, 5, 0.4))
  r <- rm_polygamma(1, meas(2.5, 0.1))
  expect_identical(nominal(r), rm_polygamma(1, 2.5))
  expect_s3_class(raised(rm_polygamma(meas(1, 0.1), 2.5)), "ricemath_invalid_input")
})

test_that("Given a batch of measurements, when called, then a type error is raised", {
  e <- raised(rm_erf(list(meas(0.5, 0.01), meas(0.6, 0.01))))
  expect_s3_class(e, "ricemath_type_error")
  expect_match(conditionMessage(e), "batch")
})
