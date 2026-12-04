//! Emits native fixture results after comparing dispatch with independent core calls.
use core::error::Error as StdError;
use ricemath_special::{Error, Float};
use ricemath_special_capi::{error_code, fault_of};
use ricemath_special_wasm::{ARGUMENT_NAMES, CallError, FUNCTION_NAMES, call};
use std::io::{self, Write};

type Failure = Box<dyn StdError>;

fn direct<T: Float>(name: &str, args: &[f64]) -> Option<Result<T, Error>> {
    macro_rules! dispatch {
        ($(($name:literal, $module:ident, $function:ident, $($arg:ident),+));+ $(;)?) => {
            match (name, args) {
                $(($name, [$($arg),+]) => Some(ricemath_special::$module::$function(
                    $(T::from_f64(*$arg)),+)),)+
                _ => None,
            }
        };
    }
    match (name, args) {
        ("polygamma", [n, x]) => {
            return Some(ricemath_special::polygamma::polygamma(
                order(*n)?,
                T::from_f64(*x),
            ));
        }
        ("expint_en", [n, x]) => {
            return Some(ricemath_special::incomplete_gamma::expint_en(
                order(*n)?,
                T::from_f64(*x),
            ));
        }
        _ => {}
    }
    dispatch! {
        ("erfi", erfcx, erfi, x);
        ("ln_erfc", erfcx, ln_erfc, x);
        ("normal_cdf", erfcx, normal_cdf, x);
        ("ln_normal_cdf", erfcx, ln_normal_cdf, x);
        ("normal_quantile", erf_inv, normal_quantile, p);
        ("normal_quantile_upper", erf_inv, normal_quantile_upper, q);
        ("ln_normal_quantile", erf_inv, ln_normal_quantile, ln_p);
        ("binomial", gamma_ratio, binomial, n, k);
        ("ln_binomial", gamma_ratio, ln_binomial, n, k);
        ("ln_pochhammer", gamma_ratio, ln_pochhammer, x, n);
        ("beta_inc_c", incomplete_beta, beta_inc_c, a, b, x);
        ("student_t_cdf", incomplete_beta, student_t_cdf, df, t);
        ("f_cdf", incomplete_beta, f_cdf, d1, d2, x);
        ("f_sf", incomplete_beta, f_sf, d1, d2, x);
        ("binomial_cdf", incomplete_beta, binomial_cdf, k, n, p);
        ("expint_e1", incomplete_gamma, expint_e1, x);
        ("hurwitz_zeta", polygamma, hurwitz_zeta, s, q);
        ("zeta", polygamma, zeta, s);
        ("zetac", polygamma, zetac, s);
        ("dirichlet_eta", polygamma, dirichlet_eta, s);
        ("dilog", polygamma, dilog, x);
        ("beta", beta, beta, a, b);
        ("beta_inc", incomplete_beta, beta_inc, a, b, x);
        ("beta_inc_inv", beta_inc_inv, beta_inc_inv, a, b, p);
        ("dawson", erfcx, dawson, x);
        ("digamma", polygamma, digamma, x);
        ("erf", erf, erf, x);
        ("erf_inv", erf_inv, erf_inv, p);
        ("erfc", erf, erfc, x);
        ("erfc_inv", erf_inv, erfc_inv, q);
        ("erfcx", erfcx, erfcx, x);
        ("gamma", gamma, gamma, x);
        ("gamma_p", incomplete_gamma, gamma_p, a, x);
        ("gamma_p_inv", gamma_inv, gamma_p_inv, a, p);
        ("gamma_q", incomplete_gamma, gamma_q, a, x);
        ("gamma_q_inv", gamma_inv, gamma_q_inv, a, q);
        ("gamma_ratio", gamma_ratio, gamma_ratio, a, b);
        ("gamma_sign", gamma, gamma_sign, x);
        ("ln_beta", beta, ln_beta, a, b);
        ("ln_gamma", gamma, ln_gamma, x);
        ("pochhammer", gamma_ratio, pochhammer, x, n);
        ("trigamma", polygamma, trigamma, x);
        ("erfi", erfcx, erfi, x);
        ("ln_erfc", erfcx, ln_erfc, x);
        ("normal_cdf", erfcx, normal_cdf, x);
        ("ln_normal_cdf", erfcx, ln_normal_cdf, x);
        ("normal_quantile", erf_inv, normal_quantile, p);
        ("normal_quantile_upper", erf_inv, normal_quantile_upper, q);
        ("ln_normal_quantile", erf_inv, ln_normal_quantile, ln_p);
        ("binomial", gamma_ratio, binomial, n, k);
        ("ln_binomial", gamma_ratio, ln_binomial, n, k);
        ("ln_pochhammer", gamma_ratio, ln_pochhammer, x, n);
    }
}

fn order(n: f64) -> Option<u32> {
    n.to_string().parse().ok()
}

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn extra_names(name: &str) -> &'static [&'static str] {
    match name {
        "erfi" | "ln_erfc" | "normal_cdf" | "ln_normal_cdf" | "dilog" => &["x"],
        "normal_quantile" => &["p"],
        "normal_quantile_upper" => &["q"],
        "ln_normal_quantile" => &["ln_p"],
        "binomial" | "ln_binomial" => &["n", "k"],
        "ln_pochhammer" => &["x", "n"],
        "beta_inc_c" => &["a", "b", "x"],
        "student_t_cdf" => &["df", "t"],
        "f_cdf" | "f_sf" => &["d1", "d2", "x"],
        "binomial_cdf" => &["k", "n", "p"],
        "hurwitz_zeta" => &["s", "q"],
        "zeta" | "zetac" | "dirichlet_eta" => &["s"],
        "polygamma" | "expint_en" => &["n", "x"],
        _ => &[],
    }
}

fn arguments(columns: &[&str], cells: &[&str]) -> Result<Vec<f64>, Failure> {
    ["a1", "a2", "a3"]
        .into_iter()
        .map(|name| {
            columns
                .iter()
                .position(|&c| c == name)
                .and_then(|i| cells.get(i).copied())
                .unwrap_or("-")
        })
        .filter(|&v| v != "-")
        .flat_map(str::split_whitespace)
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn emit<T: Float>(
    columns: &[&str],
    line: &str,
    row: &str,
    out: &mut impl Write,
) -> Result<(), Failure> {
    let cells: Vec<_> = line.split('\t').collect();
    if cells.len() > columns.len() {
        return Err(io::Error::other("wrong column count").into());
    }
    let cell = |name| {
        columns
            .iter()
            .position(|&c| c == name)
            .and_then(|i| cells.get(i).copied())
            .ok_or_else(|| io::Error::other(format!("missing column {name}")))
    };
    let name = cell("function")?;
<<<<<<< HEAD
    let args = ["a1", "a2", "a3"]
        .map(|name| cell(name).unwrap_or("-"))
        .into_iter()
        .filter(|&v| v != "-")
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    let id = FUNCTION_NAMES
=======
    let mut args = arguments(columns, &cells)?;
    let names = extra_names(name);
    if !names.is_empty() {
        args.truncate(names.len());
    }
    let expected = direct::<T>(name, &args)
        .ok_or_else(|| io::Error::other(format!("invalid core call {name} {args:?}")))?;
    let mut result = Vec::new();
    let dispatched = if let Some(id) = FUNCTION_NAMES
>>>>>>> 8d6e657db83774e12b821402364589840c2e836d
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
    {
        call::<T>(u32::try_from(id)?, &args, &mut result)
    } else {
        match expected {
            Ok(v) => {
                result.push(v.to_f64());
                Ok(())
            }
            Err(e) => Err(CallError::Core(e)),
        }
    };
    let names = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
        .and_then(|id| ARGUMENT_NAMES.get(id).copied())
        .unwrap_or(names);
    let (code, value, field) = match (dispatched, expected) {
        (Ok(()), Ok(v)) if result.len() == 1 && hex(&result) == hex(&[v.to_f64()]) => {
            (0, hex(&result), "-")
        }
        (Err(CallError::Core(actual)), Err(expected)) if actual == expected => {
            let field = match actual {
                Error::InvalidInput { name, .. } => name,
                _ => "-",
            };
            assert_eq!(
                fault_of(&actual, names).detail(),
                fault_of(&expected, names).detail()
            );
            (error_code(&actual, names), "-".into(), field)
        }
        (actual, expected) => {
            return Err(io::Error::other(format!(
                "dispatcher {actual:?}, results {result:?}, core {expected:?}"
            ))
            .into());
        }
    };
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    writeln!(
        out,
        "R\t{precision}\t{name}\t{row}\t{}\t{code}\t{value}\t{field}",
        hex(&args)
    )?;
    Ok(())
}

fn replay<T: Float>(
    text: &str,
    file: &str,
    expected: usize,
    out: &mut impl Write,
) -> Result<usize, Failure> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let (_, header) = lines
        .next()
        .ok_or_else(|| io::Error::other("missing header"))?;
    let columns: Vec<_> = header.split('\t').collect();
    let mut count = 0;
    let mut failed = 0;
    let mut stderr = io::stderr().lock();
    for (number, line) in lines {
        count += 1;
        let row = format!("{file}:{}", number + 1);
        if let Err(error) = emit::<T>(&columns, line, &row, out) {
            writeln!(stderr, "{row}: {error}")?;
            failed += 1;
        }
    }
    assert_eq!(count, expected, "{file} row count");
    if failed != 0 {
        return Err(io::Error::other(format!("{file}: {failed} failed rows")).into());
    }
    Ok(count)
}

fn extra(out: &mut impl Write) -> Result<(), Failure> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/data");
    let mut files = std::fs::read_dir(folder)?.collect::<Result<Vec<_>, _>>()?;
    files.sort_by_key(std::fs::DirEntry::path);
    let mut count = 0;
    for file in files {
        let path = file.path();
        if path.extension().is_none_or(|ext| ext != "tsv") {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let (header_number, first) = lines.next().ok_or("empty fixture")?;
        let header = first.starts_with("function\t");
        let columns: Vec<_> = if header {
            first.split('\t').collect()
        } else if first.starts_with("polygamma\t") {
            vec!["function", "a1", "a2", "o", "scale", "k", "x", "error"]
        } else {
            vec![
                "function", "a1", "a2", "a3", "o", "scale", "k", "x", "error",
            ]
        };
        for (number, line) in text
            .lines()
            .enumerate()
            .filter(|(n, l)| !(l.starts_with('#') || header && *n == header_number))
        {
            let row = format!("{}:{}", path.display(), number + 1);
            if path.to_string_lossy().contains("_f32") {
                emit::<f32>(&columns, line, &row, out)?;
            } else {
                emit::<f64>(&columns, line, &row, out)?;
            }
            count += 1;
        }
    }
    writeln!(out, "END {count}")?;
    Ok(())
}

fn main() -> Result<(), Failure> {
    let mut out = io::stdout().lock();
<<<<<<< HEAD
    if std::env::args().any(|arg| arg == "--excel") {
        let count = replay::<f64>(
            include_str!("../../tests/data/erfi_normal.tsv"),
            "erfi_normal.tsv",
            69,
            &mut out,
        )? + replay::<f64>(
            include_str!("../../tests/data/normal_quantile.tsv"),
            "normal_quantile.tsv",
            37,
            &mut out,
        )? + replay::<f64>(
            include_str!("../../tests/data/binomial.tsv"),
            "binomial.tsv",
            100,
            &mut out,
        )?;
        writeln!(out, "END {count}")?;
        return Ok(());
=======
    if std::env::args().nth(1).as_deref() == Some("--extra") {
        return extra(&mut out);
>>>>>>> 8d6e657db83774e12b821402364589840c2e836d
    }
    let f64 = replay::<f64>(
        include_str!("../../tests/fixtures/values.tsv"),
        "values.tsv",
        4057,
        &mut out,
    );
    let f32 = replay::<f32>(
        include_str!("../../tests/fixtures/values_f32.tsv"),
        "values_f32.tsv",
        3139,
        &mut out,
    );
    writeln!(out, "END {}", f64? + f32?)?;
    Ok(())
}
