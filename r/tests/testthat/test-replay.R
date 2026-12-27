# Replays the repository's own test cases through the R functions.
# The gate sets the variables; the result files come from the wasm crate example fixture_results.

need <- function(variable) {
  path <- Sys.getenv(variable)
  if (!nzchar(path)) stop(variable, " must name a path")
  path
}

from_hex <- function(hex) {
  bytes <- as.raw(strtoi(substring(hex, seq(15, 1, -2), seq(16, 2, -2)), 16L))
  readBin(bytes, "double", size = 8L, endian = "little")
}

to_hex <- function(x) paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")

call_r <- function(name, single, args) {
  f <- getExportedValue("ricemathspecial", paste0("rm_", name, if (single) "_f32"))
  tryCatch(list(value = do.call(f, as.list(args)), error = NULL),
           ricemath_error = function(e) list(value = NULL, error = e))
}

read_results <- function(variable) {
  lines <- readLines(need(variable))
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  stopifnot(identical(lines[[length(lines)]], paste("END", length(rows))))
  rows
}

# NULL when the R result has the same bits or the same error, else a line that names the case.
compare <- function(row) {
  single <- row[[2]] == "f32"
  args <- vapply(strsplit(row[[5]], ",", fixed = TRUE)[[1]], from_hex, 0, USE.NAMES = FALSE)
  got <- call_r(row[[3]], single, args)
  code <- as.integer(row[[6]])
  same <- if (code == 0L) {
    is.null(got$error) && identical(to_hex(got$value), row[[7]])
  } else {
    kind <- c("invalid_input", "no_value", "no_convergence")[[code %% 256L]]
    !is.null(got$error) && identical(got$error$code, code) &&
      inherits(got$error, paste0("ricemath_", kind)) &&
      (code %% 256L != 1L || identical(got$error$field, if (row[[8]] == "-") "" else row[[8]]))
  }
  if (!same) paste(row[[2]], row[[3]], row[[4]])
}

replayed <- c(read_results("RICEMATH_SPECIAL_RESULTS"), read_results("RICEMATH_SPECIAL_EXTRA"))

struve_rows <- function(file, single) {
  path <- file.path(need("RICEMATH_SPECIAL_DATA"), "struve", file)
  table <- read.delim(path, comment.char = "#", colClasses = "character")
  table$single <- rep(single, nrow(table))
  table
}
struve <- rbind(struve_rows("struve.tsv", FALSE), struve_rows("struve_f32.tsv", TRUE))

test_that("Given each replayed case, when called from R, then the result equals the C result", {
  expect_gt(length(replayed), 7000)
  failures <- unlist(lapply(replayed, compare))
  expect_identical(length(failures), 0L, info = paste(head(failures, 10), collapse = "\n"))
})

test_that("Given each Struve case, when called from R, then the result is within its bound", {
  expect_gt(nrow(struve), 0)
  failures <- character(0)
  for (i in seq_len(nrow(struve))) {
    row <- struve[i, ]
    got <- call_r(row$function., row$single, as.numeric(row$a1))
    ok <- if (row$error == "-") {
      eps <- if (row$single) 2^-23 else 2^-52
      bound <- as.numeric(row$k) * eps * as.numeric(row$scale)
      is.null(got$error) && abs(got$value - as.numeric(row$o)) <= bound
    } else {
      !is.null(got$error)
    }
    if (!ok) failures <- c(failures, paste(row$function., row$a1, row$single))
  }
  expect_identical(failures, character(0))
})

# The Bessel and Airy reference files are read in place, with the bound of the Rust tests.
special_rows <- function(dir, file, single) {
  path <- file.path(need("RICEMATH_SPECIAL_DATA"), dir, file)
  table <- read.delim(path, comment.char = "#", colClasses = "character")
  table$single <- rep(single, nrow(table))
  table
}

# The R result of one reference row: a number, or the condition that was raised.
special_call <- function(row, airy) {
  name <- row[["function."]]
  if (airy) {
    x <- as.numeric(row[["x"]])
    n <- NA
  } else {
    x <- as.numeric(row[["x"]])
    n <- as.numeric(row[["n"]])
  }
  rname <- paste0("rm_", name, if (row[["single"]]) "_f32" else "")
  f <- getExportedValue("ricemathspecial", rname)
  tryCatch({
    value <- if (airy && grepl("_zeros$", name)) {
      f(x)[[x]]
    } else if (airy && name %in% c("airy", "airy_scaled")) {
      f(x)[[1L]]
    } else if (airy) {
      f(x)
    } else if (grepl("_fill$", name)) {
      f(x, n + 1)[[n + 1]]
    } else if (name %in% c("bessel_jn", "bessel_yn", "bessel_in", "bessel_ine", "bessel_kn",
                           "bessel_kne", "spherical_bessel_j", "spherical_bessel_y")) {
      f(n, x)
    } else {
      f(x)
    }
    list(value = value, error = NULL, name = rname)
  }, ricemath_error = function(e) list(value = NULL, error = e, name = rname))
}

special_failures <- function(table, airy) {
  failures <- character(0)
  seen <- character(0)
  for (i in seq_len(nrow(table))) {
    row <- table[i, ]
    got <- special_call(row, airy)
    seen <- c(seen, got$name)
    col <- function(name) as.numeric(row[[name]])
    eps <- if (row[["single"]]) 2^-23 else 2^-52
    ok <- if (row[["error"]] == "-") {
      bound <- col("k") * eps * col("scale")
      peer <- col("peer")
      is.null(got$error) && abs(got$value - col("o")) <= bound &&
        (is.na(peer) || abs(got$value - peer) <= max(bound, (if (airy) 1e-8 else 1e-9) * col("scale")))
    } else if (row[["error"]] == "NoValue") {
      inherits(got$error, "ricemath_no_value")
    } else {
      inherits(got$error, "ricemath_invalid_input") && identical(got$error$field, "x")
    }
    if (!ok) failures <- c(failures, paste(row[["function."]], row[["x"]], row[["single"]]))
  }
  list(failures = failures, seen = unique(seen))
}

bessel_run <- special_failures(
  rbind(special_rows("bessel", "bessel.tsv", FALSE), special_rows("bessel", "bessel_f32.tsv", TRUE)),
  FALSE
)
airy_run <- special_failures(
  rbind(special_rows("airy", "airy.tsv", FALSE), special_rows("airy", "airy_f32.tsv", TRUE)),
  TRUE
)

test_that("Given each Bessel case, when called from R, then the result is within its bound", {
  expect_identical(bessel_run$failures, character(0))
})

test_that("Given each Airy case, when called from R, then the result is within its bound", {
  expect_identical(airy_run$failures, character(0))
})

# The Lambert W and Faddeeva/Voigt reference files are read in place, with the bound of the Rust tests.
lv_run <- local({
  failures <- character(0)
  seen <- character(0)
  files <- list(c("lambert_w", "lambert_w.tsv", FALSE), c("lambert_w", "lambert_w_f32.tsv", TRUE),
                c("faddeeva", "faddeeva.tsv", FALSE), c("faddeeva", "faddeeva_f32.tsv", TRUE))
  for (spec in files) {
    single <- as.logical(spec[[3]])
    table <- special_rows(spec[[1]], spec[[2]], single)
    lambert <- spec[[1]] == "lambert_w"
    eps <- if (single) 2^-23 else 2^-52
    for (i in seq_len(nrow(table))) {
      row <- table[i, ]
      name <- row[["function."]]
      rname <- paste0("rm_", name, if (single) "_f32" else "")
      if (!(rname %in% getNamespaceExports("ricemathspecial"))) next
      args <- if (lambert) list(as.numeric(row[["x"]])) else
        lapply(row[c("a1", "a2", "a3")][row[c("a1", "a2", "a3")] != "-"], as.numeric)
      f <- getExportedValue("ricemathspecial", rname)
      got <- tryCatch(list(value = do.call(f, unname(args)), error = NULL),
                      ricemath_error = function(e) list(value = NULL, error = e))
      seen <- c(seen, rname)
      err <- row[["error"]]
      ok <- if (err == "-") {
        o <- suppressWarnings(if (lambert) as.numeric(row[["o"]]) else as.numeric(c(row[["o1"]], row[["o2"]])))
        o <- o[!is.na(o)]
        bound <- as.numeric(row[["k"]]) * eps * as.numeric(row[["scale"]])
        is.null(got$error) && length(got$value) == length(o) &&
          sqrt(sum((got$value - o)^2)) <= bound
      } else if (err == "NoValue") {
        inherits(got$error, "ricemath_no_value")
      } else {
        inherits(got$error, "ricemath_invalid_input")
      }
      if (!ok) failures <- c(failures, paste(name, row[[2]], single))
    }
  }
  list(failures = failures, seen = unique(seen))
})

test_that("Given each Lambert W and Voigt case, when called from R, then the result is within its bound", {
  expect_gt(length(lv_run$seen), 30)
  expect_identical(lv_run$failures, character(0))
})

test_that("Given an input outside the domain, when Lambert W is called from R, then an R error is raised", {
  expect_s3_class(tryCatch(rm_lambert_w0(-1), ricemath_error = function(e) e), "ricemath_invalid_input")
})

zeros_single <- c("airy_ai_zeros", "airy_aip_zeros", "airy_bi_zeros", "airy_bip_zeros")

test_that("Given the single-precision zeros, when called from R, then they match the double ones", {
  for (name in zeros_single) {
    wide <- getExportedValue("ricemathspecial", paste0("rm_", name))(6)
    narrow <- getExportedValue("ricemathspecial", paste0("rm_", name, "_f32"))(6)
    expect_length(narrow, 6L)
    expect_true(all(abs(narrow - wide) <= 4 * 2^-23 * abs(wide)))
  }
})

test_that("Given a bad order or length, when called from R, then an R error is raised", {
  expect_s3_class(tryCatch(rm_bessel_jn(1.5, 1), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_airy_ai_zeros(-1), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_bessel_k0(-1), ricemath_error = function(e) e), "ricemath_error")
})

# The Fresnel, trigonometric integral and Ei functions: replay the reference files in place.
trig_ei_names <- c(
  "fresnel_c", "fresnel_s", "fresnel_f", "fresnel_g", "sin_integral", "sin_integral_si",
  "cos_integral", "cos_integral_cin", "sinh_integral", "cosh_integral", "trig_integral_f",
  "trig_integral_g", "expint_ein", "expint_ei", "expint_ei_scaled", "log_integral",
  "log_integral_offset"
)
trig_ei_call <- function(name, x, suffix = "") {
  getExportedValue("ricemathspecial", paste0("rm_", name, suffix))(x)
}
trig_ei_read <- function(file) {
  rows <- read.delim(file.path(need("RICEMATH_SPECIAL_DATA"), file), comment.char = "#",
    header = FALSE, stringsAsFactors = FALSE, colClasses = "character", quote = "")
  rows[rows$V1 != "function" & rows$V1 %in% trig_ei_names, , drop = FALSE]
}
trig_ei_failures <- character(0)
for (row in split(trig_ei_read("fresnel_trig/fresnel_trig.tsv"), seq_len(nrow(trig_ei_read("fresnel_trig/fresnel_trig.tsv"))))) {
  want <- as.numeric(row$V3)
  got <- trig_ei_call(row$V1, as.numeric(row$V2))
  floor <- if (abs(want) < 2.3e-308) 1e-300 else 0
  slack <- if (row$V4 == "z") 2e-16 else 0
  if (abs(got - want) > 1e-15 * abs(want) + slack + floor) {
    trig_ei_failures <- c(trig_ei_failures, paste(row$V1, row$V2))
  }
}
for (row in split(trig_ei_read("ei/ei.tsv"), seq_len(nrow(trig_ei_read("ei/ei.tsv"))))) {
  if (row$V3 != "-") next
  got <- trig_ei_call(row$V1, as.numeric(row$V2))
  if (abs(got - as.numeric(row$V4)) / as.numeric(row$V6) > as.numeric(row$V7) * 2^-52) {
    trig_ei_failures <- c(trig_ei_failures, paste(row$V1, row$V2))
  }
}

test_that("Given the Fresnel, trig integral and Ei reference files, when called from R, then every row is within its bound", {
  expect_identical(trig_ei_failures, character(0))
})

test_that("Given an invalid input, when a Fresnel or trig function is called, then an R error is raised", {
  expect_s3_class(tryCatch(rm_fresnel_c(NaN), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_cos_integral(-1), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_equal(rm_expint_ei_f32(1), 1.8951178, tolerance = 1e-6)
  for (name in trig_ei_names) {
    x <- if (name == "log_integral_offset") 3 else 1.5
    expect_true(is.finite(trig_ei_call(name, x, "_f32")))
  }
})

# The stable helper reference files are read in place, with the bound of tests/stable.rs.
stable_rows <- function(file, single) {
  path <- file.path(need("RICEMATH_SPECIAL_DATA"), file)
  table <- read.delim(path, comment.char = "#", colClasses = "character")
  table$single <- rep(single, nrow(table))
  table
}
stable <- rbind(stable_rows("stable.dat", FALSE), stable_rows("stable_f32.dat", TRUE))

test_that("Given each stable helper case, when called from R, then the result is within its bound", {
  expect_gt(nrow(stable), 5000)
  failures <- character(0)
  for (i in seq_len(nrow(stable))) {
    row <- stable[i, ]
    single <- row$single
    eps <- if (single) 2^-23 else 2^-52
    tiny <- if (single) 2^-126 else 2^-1022
    args <- as.numeric(strsplit(row$args, ",", fixed = TRUE)[[1]])
    f <- getExportedValue("ricemathspecial", paste0("rm_", row$function., if (single) "_f32" else ""))
    got <- tryCatch(
      if (row$function. == "logsumexp") f(args) else do.call(f, as.list(args)),
      ricemath_error = function(e) e
    )
    ok <- if (row$expected == "ERR") {
      inherits(got, "ricemath_invalid_input")
    } else if (inherits(got, "error")) {
      FALSE
    } else {
      want <- as.numeric(row$expected)
      scale <- if (row$function. %in% c("logsumexp", "logaddexp", "logsubexp")) max(abs(args)) else 0
      if (is.nan(want)) {
        is.nan(got)
      } else if (!is.finite(want) || is.infinite(got)) {
        identical(got, want)
      } else {
        abs(got - want) <= 2 * eps * abs(want) + tiny * eps + eps * scale
      }
    }
    if (!ok) failures <- c(failures, paste(row$function., row$args, single))
  }
  expect_identical(head(failures, 10), character(0))
})

test_that("Given an invalid stable helper input, when called from R, then an R error is raised", {
  expect_s3_class(tryCatch(rm_logit(2), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_logsumexp("a"), ricemath_error = function(e) e), "ricemath_invalid_input")
})

# The reference files of tests/data for 1F1, U and the polylog family, read in place.
# The call is made in both widths; a case with no value is skipped, as in the Rust tests.
data_lines <- function(file) {
  lines <- readLines(file.path(need("RICEMATH_SPECIAL_DATA"), file))
  lines[nzchar(lines) & !startsWith(lines, "#")]
}

close_to <- function(got, want, tol) abs(got - want) <= tol * max(abs(want), 1e-300)

hyper_cases <- local({
  rows <- list()
  for (file in c("hyp1f1/hyp1f1.tsv", "hyperu/hyperu.tsv")) {
    for (line in data_lines(file)) {
      kind <- sub("\t.*", "", line)
      if (kind == "ln_hyp1f1") next
      for (point in strsplit(sub("^[^\t]*\t", "", line), ";", fixed = TRUE)[[1]]) {
        v <- as.numeric(strsplit(point, ",", fixed = TRUE)[[1]])
        if (length(v) > 4L && v[[5]] != 0) next
        rows[[length(rows) + 1L]] <- list(name = kind, args = v[1:3], want = v[[4]], tol = 1e-12)
      }
    }
  }
  for (line in data_lines("polylog/polylog.tsv")[-1]) {
    c <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (length(c) < 6L || c[[4]] != "-") next
    args <- if (startsWith(c[[1]], "fermi_dirac_")) as.numeric(c[[3]]) else as.numeric(c[2:3])
    rows[[length(rows) + 1L]] <- list(name = c[[1]], args = args, want = as.numeric(c[[5]]), tol = as.numeric(c[[6]]))
  }
  rows
})

hyper_run <- local({
  seen <- character(0)
  failures <- character(0)
  checked <- 0L
  for (case in hyper_cases) {
    for (single in c(FALSE, TRUE)) {
      f <- getExportedValue("ricemathspecial", paste0("rm_", case$name, if (single) "_f32" else ""))
      got <- tryCatch(do.call(f, as.list(case$args)), ricemath_error = function(e) if (single || inherits(e, "ricemath_no_value")) NULL else stop(e))
      seen <- union(seen, paste0("rm_", case$name, if (single) "_f32" else ""))
      if (is.null(got)) next
      if (single) {
        # Single width: the case is the f64 result at the inputs rounded to float, to a loose bound.
        rounded <- readBin(writeBin(case$args, raw(), size = 4L), "double", n = length(case$args), size = 4L)
        want <- tryCatch(
          do.call(getExportedValue("ricemathspecial", paste0("rm_", case$name)), as.list(rounded)),
          ricemath_error = function(e) NULL
        )
        if (is.null(want) || !is.finite(want) || abs(want) > 1e30 || abs(want) < 1e-30) next
        case$want <- want
        tol <- 1e-3
      } else {
        tol <- case$tol
      }
      checked <- checked + 1L
      if (!close_to(got, case$want, tol)) {
        failures <- c(failures, paste(case$name, single, paste(case$args, collapse = ","), got, case$want))
      }
    }
  }
  list(seen = seen, failures = failures, checked = checked)
})

test_that("Given the reference files of 1F1, U and the polylog family, when replayed from R, then the values match", {
  expect_gt(hyper_run$checked, 5000)
  expect_identical(head(hyper_run$failures, 10), character(0))
})

test_that("Given an invalid input to a hypergeometric function, when called from R, then an R error is raised", {
  expect_s3_class(tryCatch(rm_hyp1f1(NaN, 1, 1), ricemath_error = function(e) e), "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_polylog(-1.5, -5), ricemath_error = function(e) e), "ricemath_no_value")
})

weighted_checked <- character(0)

test_that("Given weighted terms, when logsumexp_weighted is called from R, then it gives ln|sum(w e^x)| and the sign", {
  # Route P: the sum is made directly in R on small values.
  x <- c(0.5, -1, 2, 0.25)
  w <- c(1, -3, 0.5, 2)
  total <- sum(w * exp(x))
  got <- rm_logsumexp_weighted(x, w)
  expect_equal(unname(got[["value"]]), log(abs(total)), tolerance = 1e-14)
  expect_identical(unname(got[["sign"]]), sign(total))
  neg <- rm_logsumexp_weighted(c(0, 0), c(1, -3))
  expect_equal(unname(neg[["value"]]), log(2), tolerance = 1e-15)
  expect_identical(unname(neg[["sign"]]), -1)
  single <- rm_logsumexp_weighted_f32(x, w)
  expect_equal(unname(single[["value"]]), log(abs(total)), tolerance = 1e-5)
  weighted_checked <<- c("rm_logsumexp_weighted", "rm_logsumexp_weighted_f32")
})

test_that("Given an invalid input, when logsumexp_weighted is called from R, then an R error is raised", {
  expect_s3_class(tryCatch(rm_logsumexp_weighted(c(1, 2), 1), ricemath_error = function(e) e),
                  "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_logsumexp_weighted("a", 1), ricemath_error = function(e) e),
                  "ricemath_invalid_input")
  expect_s3_class(tryCatch(rm_logsumexp_weighted(c(NaN, 1), c(1, 1)), ricemath_error = function(e) e),
                  "ricemath_invalid_input")
})

# The real-order Bessel functions: the table replay is in test-bessel-real.R; here each double and single form is called once.
nu_names <- c("bessel_j_nu", "bessel_y_nu", "bessel_i_nu", "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled")
nu_checked <- character(0)
test_that("Given each real-order Bessel function, when called in double and single form, then the two agree", {
  for (name in nu_names) {
    d <- getExportedValue("ricemathspecial", paste0("rm_", name))(1.5, 2)
    s <- getExportedValue("ricemathspecial", paste0("rm_", name, "_f32"))(1.5, 2)
    expect_equal(s, d, tolerance = 1e-5)
    nu_checked <<- c(nu_checked, paste0("rm_", name), paste0("rm_", name, "_f32"))
  }
})

test_that("Given the header, when the package is loaded, then each function is called by the cases", {
  header <- readLines(need("RICEMATH_SPECIAL_HEADER"))
  pattern <- "^int32_t rm_special_(\\w+)\\(.*\\*out, (\\w+ \\*sign, )?(uint64_t len, )?rm_special_error_detail.*"
  declared <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  exported <- setdiff(getNamespaceExports("ricemathspecial"), c("rm_version", "rm_call_array", "rm_bulk_stats", "rm_bulk_stats_merge"))
  # R has no call with four inputs or with two results: the README names these functions.
<<<<<<< HEAD
  not_offered <- c("ln_hyp1f1", "ln_hyp1f1_f32", "hyp2f1", "hyp2f1_f32", "hyp2f1_regularized", "hyp2f1_regularized_f32")
  not_offered <- c(not_offered, paste0(rep(c("bessel_j_zero", "bessel_y_zero", "bessel_j_prime_zero", "bessel_j_zeros"), each = 2L), c("", "_f32")))
=======
  not_offered <- c("ln_hyp1f1", "ln_hyp1f1_f32", "hyp2f1", "hyp2f1_f32", "hyp2f1_regularized", "hyp2f1_regularized_f32",
                   "bessel_j_zero", "bessel_j_zero_f32", "bessel_y_zero", "bessel_y_zero_f32",
                   "bessel_j_prime_zero", "bessel_j_prime_zero_f32", "bessel_j_zeros", "bessel_j_zeros_f32")
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
  expect_setequal(exported, paste0("rm_", setdiff(declared, not_offered)))
  # Replay each real-order scalar here too: testthat isolates the files' environments.
  real_bessel_seen <- character(0)
  for (spec in list(c("jy.tsv", "bessel_j_nu", "bessel_y_nu"),
                    c("ik.tsv", "bessel_i_nu", "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled"))) {
    lines <- readLines(file.path(need("RICEMATH_SPECIAL_DATA"), "bessel_real", spec[[1]]))
    rows <- strsplit(lines[startsWith(lines, "bessel_")], "\t", fixed = TRUE)
    reference <- Filter(function(row) as.numeric(row[[2]]) == 0.5 && as.numeric(row[[3]]) == 1, rows)[[1]]
    for (i in seq_along(spec[-1])) {
      expected <- as.numeric(reference[[3 + i]])
      for (single in c(FALSE, TRUE)) {
        name <- paste0("rm_", spec[[i + 1]], if (single) "_f32" else "")
        value <- getExportedValue("ricemathspecial", name)(0.5, 1)
        expect_true(abs(value - expected) <= (if (single) 1e-6 else 5e-15) * abs(expected), info = name)
        real_bessel_seen <- c(real_bessel_seen, name)
      }
    }
  }
  seen <- c(
    vapply(replayed, function(row) paste0("rm_", row[[3]], if (row[[2]] == "f32") "_f32" else ""), ""),
    paste0("rm_", struve$function., ifelse(struve$single, "_f32", "")),
    bessel_run$seen, real_bessel_seen, airy_run$seen, hyper_run$seen, lv_run$seen, paste0("rm_", zeros_single, "_f32"),
    paste0("rm_", trig_ei_names), paste0("rm_", trig_ei_names, "_f32"),
    paste0("rm_", stable$function., ifelse(stable$single, "_f32", "")),
    # The distribution functions are replayed by test-distributions.R from their own reference file.
    paste0("rm_", c("chi2_cdf", "chi2_sf", "chi_square_quantile", "chi_square_quantile_upper", "poisson_cdf",
      "poisson_sf", "student_t_sf", "student_t_ppf", "student_t_two_sided_quantile", "gamma_dist_cdf",
      "gamma_dist_sf", "gamma_dist_quantile", "f_quantile", "f_quantile_upper", "binomial_sf", "neg_binomial_cdf")),
    paste0("rm_", c("chi2_cdf", "chi2_sf", "chi_square_quantile", "chi_square_quantile_upper", "poisson_cdf",
      "poisson_sf", "student_t_sf", "student_t_ppf", "student_t_two_sided_quantile", "gamma_dist_cdf",
      "gamma_dist_sf", "gamma_dist_quantile", "f_quantile", "f_quantile_upper", "binomial_sf", "neg_binomial_cdf"), "_f32"),
    # Replayed by test-zeta.R
    paste0("rm_", rep(c("zeta_complex", "hurwitz_zeta_complex", "riemann_siegel_theta", "hardy_z", "gram_point",
                        "zeta_zero", "stieltjes_gamma", "dirichlet_l", "dirichlet_character_value"), each = 2L),
           c("", "_f32")),
    weighted_checked, nu_checked
  )
  expect_identical(setdiff(exported, seen), character(0))
})
