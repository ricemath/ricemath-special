real_bessel_seen <- character(0)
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
    real_bessel_seen <<- unique(c(real_bessel_seen, paste0("rm_", row[[1]])))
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

test_that("Given I and K references, when both precisions are called, then Rust bounds hold", {
  for (row in table_rows(data_file("bessel_real", "ik.tsv"))) {
    nu <- as.numeric(row[[2]])
    x <- as.numeric(row[[3]])
    functions <- c("bessel_i_nu", "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled")
    for (i in seq_along(functions)) {
      expected <- suppressWarnings(as.numeric(row[[3 + i]]))
      if (is.na(expected)) next
      for (single in c(FALSE, TRUE)) {
        # Only exactly representable arguments and normal outputs have the f32 oracle bound.
        exact32 <- function(v) readBin(writeBin(v, raw(), size = 4), "numeric", n = 1, size = 4)
        if (single && (nu != exact32(nu) || x != exact32(x) || abs(expected) < 1e-30 || abs(expected) > 1e37)) next
        name <- paste0("rm_", functions[[i]], if (single) "_f32" else "")
        got <- getExportedValue("ricemathspecial", name)(nu, x)
        bound <- if (single) 1e-6 else if (abs(nu) >= 1 && x >= 0.5 * abs(nu) && x <= 2 * abs(nu)) 1e-13 else 5e-15
        expect_true(abs(got - expected) <= bound * abs(expected), info = name)
        real_bessel_seen <<- unique(c(real_bessel_seen, name))
      }
    }
  }
})

test_that("Given J and Y references, when float calls succeed, then their reference bound holds", {
  for (name in c("bessel_j_nu", "bessel_y_nu")) {
    for (row in table_rows(data_file("bessel_real", "jy.tsv"))) {
      nu <- as.numeric(row[[2]])
      x <- as.numeric(row[[3]])
      if (nu != 0.5 || x != 1) next
      rname <- paste0("rm_", name, "_f32")
      got <- getExportedValue("ricemathspecial", rname)(nu, x)
      expected <- as.numeric(row[[if (name == "bessel_j_nu") 4 else 5]])
      expect_true(abs(got - expected) <= 1e-6 * abs(expected))
      real_bessel_seen <<- unique(c(real_bessel_seen, rname))
    }
  }
})
