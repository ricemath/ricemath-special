# Replays the reference files of tests/data/zeta_complex through the R functions.

zeta_rows <- function(name) {
  data <- Sys.getenv("RICEMATH_SPECIAL_DATA")
  if (!nzchar(data)) stop("RICEMATH_SPECIAL_DATA must name a path")
  lines <- c(readLines(file.path(data, "zeta_complex", "zeta_complex.tsv")),
             readLines(file.path(data, "zeta_complex", "dirichlet_characters.tsv")))
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function\t")]
  parts <- strsplit(lines, "\t", fixed = TRUE)
  parts <- Filter(function(p) identical(p[[1L]], name), parts)
  lapply(parts, function(p) as.numeric(p[-1L]))
}

zeta_rel <- function(got, r) {
  sqrt((got[[1L]] - r[[5L]])^2 + (got[[2L]] - r[[6L]])^2) / max(1, sqrt(r[[5L]]^2 + r[[6L]]^2))
}

test_that("Given the zeta reference rows, when the complex functions run, then they agree within the Rust tolerance", {
  for (r in zeta_rows("zeta_complex")) expect_lt(zeta_rel(rm_zeta_complex(r[[1L]], r[[2L]]), r), 1e-9)
  for (r in zeta_rows("hurwitz_zeta_complex")) {
    expect_lt(zeta_rel(rm_hurwitz_zeta_complex(r[[1L]], r[[2L]], r[[3L]]), r), 1e-10)
  }
  for (r in zeta_rows("dirichlet_l")) {
    expect_lt(zeta_rel(rm_dirichlet_l(r[[3L]], r[[4L]], r[[1L]], r[[2L]]), r), 1e-9)
  }
  for (r in zeta_rows("dirichlet_value")) {
    got <- rm_dirichlet_character_value(r[[1L]], r[[2L]], r[[3L]])
    expect_lt(sqrt((got[[1L]] - r[[5L]])^2 + (got[[2L]] - r[[6L]])^2), 1e-14)
  }
})

test_that("Given the real reference rows, when the real functions run, then they agree within the Rust tolerance", {
  for (r in zeta_rows("riemann_siegel_theta")) {
    expect_lt(abs(rm_riemann_siegel_theta(r[[1L]]) - r[[5L]]) / max(1, abs(r[[5L]])), 1e-10)
  }
  for (r in zeta_rows("hardy_z")) {
    expect_lt(abs(rm_hardy_z(r[[1L]]) - r[[5L]]), if (r[[1L]] < 1e4) 1e-9 else 5e-8)
  }
  for (r in zeta_rows("gram_point")) expect_lt(abs(rm_gram_point(r[[1L]]) - r[[5L]]), 1e-8)
  for (r in zeta_rows("zeta_zero")) expect_lt(abs(rm_zeta_zero(r[[1L]]) - r[[5L]]), 1e-7)
  for (r in zeta_rows("stieltjes_gamma")) {
    expect_lte(abs(rm_stieltjes_gamma(r[[1L]]) - r[[5L]]), 1e-15 * max(1, abs(r[[5L]])))
  }
  expect_lt(abs(rm_hardy_z_f32(14.0) - rm_hardy_z(14.0)), 1e-3)
  expect_length(rm_zeta_complex_f32(2, 0), 2L)
  expect_length(rm_hurwitz_zeta_complex_f32(2, 0, 1), 2L)
  expect_length(rm_dirichlet_l_f32(2, 0, 1, 1), 2L)
  expect_length(rm_dirichlet_character_value_f32(1, 1, 1), 2L)
  expect_true(is.finite(rm_riemann_siegel_theta_f32(20)))
  expect_true(is.finite(rm_gram_point_f32(3)))
  expect_true(is.finite(rm_zeta_zero_f32(3)))
  expect_true(is.finite(rm_stieltjes_gamma_f32(1)))
})

test_that("Given an invalid input, when a zeta function runs, then an R error is raised", {
  expect_s3_class(tryCatch(rm_zeta_complex(0.5, 1e9), ricemath_error = function(e) e), "ricemath_error")
  expect_s3_class(tryCatch(rm_dirichlet_l(2, 0, 0, 1), ricemath_error = function(e) e), "ricemath_error")
  expect_s3_class(tryCatch(rm_dirichlet_l(2, 0, -1, 1), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_zeta_zero(-1), ricemath_error = function(e) e), "ricemath_invalid_input")
})
