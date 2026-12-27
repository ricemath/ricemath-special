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

test_that("Given a function that is not supported, when called, then an R error carries the text", {
  e <- raised(rm_bessel_j_nu(-0.5, 0))
  expect_s3_class(e, "ricemath_no_value")
  expect_match(conditionMessage(e), "not supported")
  expect_s3_class(raised(rm_bessel_i_nu(NaN, 1)), "ricemath_invalid_input")
})

test_that("Given the I and K table, when called, then each R function matches the reference", {
  answered <- 0L
  single_checked <- character(0)
  for (row in table_rows(data_file("bessel_real", "ik.tsv"))) {
    name <- row[[1]]
    if (name == "bessel_ik_nu") next
    column <- 4L + as.integer(grepl("bessel_k", name, fixed = TRUE)) +
      2L * as.integer(endsWith(name, "scaled"))
    if (row[[column]] == "-") next
    nu <- as.numeric(row[[2]])
    x <- as.numeric(row[[3]])
    want <- as.numeric(row[[column]])
    f <- getExportedValue("ricemathspecial", paste0("rm_", name))
    expect_true(abs(f(nu, x) - want) <= 1e-13 * abs(want) + 1e-15,
                info = paste(row, collapse = " "))
    answered <- answered + 1L
    if (abs(nu) <= 2 && x >= 0.5 && x <= 10) {
      f32 <- getExportedValue("ricemathspecial", paste0("rm_", name, "_f32"))
      expect_true(abs(f32(nu, x) - want) <= 1e-5 * abs(want) + 1e-7)
      single_checked <- union(single_checked, name)
    }
  }
  expect_gte(answered, 800L)
  expect_setequal(single_checked, c("bessel_i_nu", "bessel_k_nu",
                                   "bessel_i_nu_scaled", "bessel_k_nu_scaled"))
})

test_that("Given the J and Y table, when called in single precision, then values agree", {
  checked <- character(0)
  for (row in table_rows(data_file("bessel_real", "jy.tsv"))) {
    name <- row[[1]]
    if (name == "bessel_jy_nu") next
    nu <- as.numeric(row[[2]])
    x <- as.numeric(row[[3]])
    if (abs(nu) > 2 || x < 0.5 || x > 2) next
    want <- suppressWarnings(as.numeric(row[[if (name == "bessel_j_nu") 4 else 5]]))
    if (is.na(want)) next
    f <- getExportedValue("ricemathspecial", paste0("rm_", name, "_f32"))
    got <- tryCatch(f(nu, x), ricemath_no_value = function(e) NULL)
    if (is.null(got)) next
    expect_true(abs(got - want) <= 1e-5 * abs(want) + 1e-7)
    checked <- union(checked, name)
  }
  expect_setequal(checked, c("bessel_j_nu", "bessel_y_nu"))
})

test_that("Given existing complex functions, when bindings are regenerated, then both components remain", {
  for (name in c("faddeeva_w", "erf_complex", "erfc_complex", "erfi_complex", "zeta_complex")) {
    for (suffix in c("", "_f32")) {
      f <- getExportedValue("ricemathspecial", paste0("rm_", name, suffix))
      expect_length(f(0.5, 1), 2L, info = paste0(name, suffix))
    }
  }
})
