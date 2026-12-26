# Given the distribution reference file of tests/data, replay each row with the tolerance of the row.
.dist_file <- function() file.path(Sys.getenv("RICEMATH_SPECIAL_DATA"), "distributions", "distributions.tsv")

test_that("Given the reference rows, when each is replayed, then the result is within the tolerance of the row", {
  lines <- readLines(.dist_file())
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")][-1L]
  count <- 0L
  errors <- 0L
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    fn <- get(paste0("rm_", f[1L]))
    n <- if (grepl("^(gamma_dist|f_quantile|binomial|neg_binomial)", f[1L])) 3L else 2L
    args <- unname(as.list(vapply(f[2:4], function(x) if (x == "-") 0.5 else as.numeric(x), numeric(1L))[seq_len(n)]))
    if (f[8L] != "-") {
      expect_error(do.call(fn, args), class = "ricemath_error")
      errors <- errors + 1L
      next
    }
    got <- do.call(fn, args)
    want <- as.numeric(f[5L])
    err <- if (want == 0) abs(got) else abs((got - want) / want)
    if (err > as.numeric(f[7L])) fail(sprintf("%s: %g != %g", f[1L], got, want))
    count <- count + 1L
  }
  expect_gte(count, 1000L)
  expect_gte(errors, 1L)
})

test_that("Given a degrees of freedom that is not positive, when rm_chi2_cdf is called, then it names the argument", {
  e <- tryCatch(rm_chi2_cdf(1, -1), ricemath_error = function(e) e)
  expect_s3_class(e, "ricemath_invalid_input")
})

.dist_names <- c("chi2_cdf", "chi2_sf", "chi_square_quantile", "chi_square_quantile_upper", "poisson_cdf",
                 "poisson_sf", "student_t_sf", "student_t_ppf", "student_t_two_sided_quantile", "gamma_dist_cdf",
                 "gamma_dist_sf", "gamma_dist_quantile", "f_quantile", "f_quantile_upper", "binomial_sf",
                 "neg_binomial_cdf")

test_that("Given a plain argument list, when the f32 form is called, then it agrees with the f64 form", {
  for (name in .dist_names) {
    n <- if (grepl("^(gamma_dist|f_quantile|binomial|neg_binomial)", name)) 3L else 2L
    args <- list(2, 3, 0.4)[seq_len(n)]
    if (grepl("quantile|ppf", name)) args[[1L]] <- 0.3
    want <- do.call(get(paste0("rm_", name)), args)
    got <- do.call(get(paste0("rm_", name, "_f32")), args)
    expect_equal(got, want, tolerance = 1e-5, info = name)
  }
})
