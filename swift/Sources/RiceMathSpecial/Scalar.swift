// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathSpecial

public struct FresnelResult: Sendable, Equatable {
    public let outA: Double
    public let outB: Double
}

public struct FresnelResultFloat: Sendable, Equatable {
    public let outA: Float
    public let outB: Float
}

public struct SinCosIntegralResult: Sendable, Equatable {
    public let outA: Double
    public let outB: Double
}

public struct SinCosIntegralResultFloat: Sendable, Equatable {
    public let outA: Float
    public let outB: Float
}

public struct BesselJyNuResult: Sendable, Equatable {
    public let outA: Double
    public let outB: Double
}

public struct BesselJyNuResultFloat: Sendable, Equatable {
    public let outA: Float
    public let outB: Float
}

public struct BesselIkNuResult: Sendable, Equatable {
    public let outA: Double
    public let outB: Double
}

public struct BesselIkNuResultFloat: Sendable, Equatable {
    public let outA: Float
    public let outB: Float
}

extension Special {
    public static func gamma(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gamma(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnGamma(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_gamma(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnGamma(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_gamma_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaSign(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_sign(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaSign(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_sign_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func digamma(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_digamma(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func digamma(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_digamma_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigamma(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trigamma(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigamma(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trigamma_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erf(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erf(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfc(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfc(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcx(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfcx(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcx(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfcx_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dawson(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dawson(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dawson(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dawson_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfInv(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_inv(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfInv(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_inv_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcInv(_ q: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_inv(q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcInv(_ q: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_inv_f32(q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func beta(_ a: Double, _ b: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func beta(_ a: Float, _ b: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_f32(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnBeta(_ a: Double, _ b: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_beta(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnBeta(_ a: Float, _ b: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_beta_f32(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaRatio(_ a: Double, _ b: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_ratio(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaRatio(_ a: Float, _ b: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_ratio_f32(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func pochhammer(_ x: Double, _ n: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_pochhammer(x, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func pochhammer(_ x: Float, _ n: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_pochhammer_f32(x, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaP(_ a: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p(a, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaP(_ a: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_f32(a, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaQ(_ a: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q(a, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaQ(_ a: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_f32(a, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaPInv(_ a: Double, _ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_inv(a, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaPInv(_ a: Float, _ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_inv_f32(a, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaQInv(_ a: Double, _ q: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_inv(a, q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaQInv(_ a: Float, _ q: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_inv_f32(a, q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaInc(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaInc(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaIncInv(_ a: Double, _ b: Double, _ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_inv(a, b, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaIncInv(_ a: Float, _ b: Float, _ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_inv_f32(a, b, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chi2Cdf(_ x: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi2_cdf(x, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chi2Cdf(_ x: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi2_cdf_f32(x, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chi2Sf(_ x: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi2_sf(x, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chi2Sf(_ x: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi2_sf_f32(x, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chiSquareQuantile(_ p: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi_square_quantile(p, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chiSquareQuantile(_ p: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi_square_quantile_f32(p, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chiSquareQuantileUpper(_ q: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi_square_quantile_upper(q, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func chiSquareQuantileUpper(_ q: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_chi_square_quantile_upper_f32(q, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func poissonCdf(_ k: Double, _ mean: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_poisson_cdf(k, mean, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func poissonCdf(_ k: Float, _ mean: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_poisson_cdf_f32(k, mean, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func poissonSf(_ k: Double, _ mean: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_poisson_sf(k, mean, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func poissonSf(_ k: Float, _ mean: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_poisson_sf_f32(k, mean, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTSf(_ t: Double, _ df: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_sf(t, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTSf(_ t: Float, _ df: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_sf_f32(t, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTPpf(_ p: Double, _ df: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_ppf(p, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTPpf(_ p: Float, _ df: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_ppf_f32(p, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTTwoSidedQuantile(_ confidence: Double, _ df: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_two_sided_quantile(confidence, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTTwoSidedQuantile(_ confidence: Float, _ df: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_two_sided_quantile_f32(confidence, df, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistCdf(_ x: Double, _ shape: Double, _ scale: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_cdf(x, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistCdf(_ x: Float, _ shape: Float, _ scale: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_cdf_f32(x, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistSf(_ x: Double, _ shape: Double, _ scale: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_sf(x, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistSf(_ x: Float, _ shape: Float, _ scale: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_sf_f32(x, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistQuantile(_ p: Double, _ shape: Double, _ scale: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_quantile(p, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gammaDistQuantile(_ p: Float, _ shape: Float, _ scale: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_dist_quantile_f32(p, shape, scale, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fQuantile(_ p: Double, _ d1: Double, _ d2: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_quantile(p, d1, d2, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fQuantile(_ p: Float, _ d1: Float, _ d2: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_quantile_f32(p, d1, d2, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fQuantileUpper(_ q: Double, _ d1: Double, _ d2: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_quantile_upper(q, d1, d2, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fQuantileUpper(_ q: Float, _ d1: Float, _ d2: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_quantile_upper_f32(q, d1, d2, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomialSf(_ k: Double, _ n: Double, _ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_sf(k, n, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomialSf(_ k: Float, _ n: Float, _ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_sf_f32(k, n, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func negBinomialCdf(_ k: Double, _ r: Double, _ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_neg_binomial_cdf(k, r, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func negBinomialCdf(_ k: Float, _ r: Float, _ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_neg_binomial_cdf_f32(k, r, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1pexp(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pexp(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1pexp(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pexp_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1mexp(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1mexp(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1mexp(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1mexp_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logaddexp(_ a: Double, _ b: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logaddexp(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logaddexp(_ a: Float, _ b: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logaddexp_f32(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logsubexp(_ a: Double, _ b: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logsubexp(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logsubexp(_ a: Float, _ b: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logsubexp_f32(a, b, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logit(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logit(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logit(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logit_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expit(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expit(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expit(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expit_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logExpit(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_expit(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logExpit(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_expit_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func xlogy(_ x: Double, _ y: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlogy(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func xlogy(_ x: Float, _ y: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlogy_f32(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func xlog1py(_ x: Double, _ y: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlog1py(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func xlog1py(_ x: Float, _ y: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlog1py_f32(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func entr(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_entr(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func entr(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_entr_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func relEntr(_ x: Double, _ y: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_rel_entr(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func relEntr(_ x: Float, _ y: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_rel_entr_f32(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinc(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinc(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sincPi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc_pi(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sincPi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc_pi_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosm1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosm1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosm1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosm1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func exprel(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_exprel(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func exprel(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_exprel_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func powm1(_ x: Double, _ y: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_powm1(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func powm1(_ x: Float, _ y: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_powm1_f32(x, y, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sqrt1pm1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sqrt1pm1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sqrt1pm1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sqrt1pm1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1pmx(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pmx(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func log1pmx(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pmx_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hypot3(_ x: Double, _ y: Double, _ z: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hypot3(x, y, z, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hypot3(_ x: Float, _ y: Float, _ z: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hypot3_f32(x, y, z, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnErfc(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_erfc(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnErfc(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_erfc_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalCdf(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_cdf(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalCdf(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_cdf_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnNormalCdf(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_cdf(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnNormalCdf(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_cdf_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalQuantile(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalQuantile(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalQuantileUpper(_ q: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_upper(q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func normalQuantileUpper(_ q: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_upper_f32(q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnNormalQuantile(_ ln_p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_quantile(ln_p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnNormalQuantile(_ ln_p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_quantile_f32(ln_p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomial(_ n: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomial(_ n: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_f32(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnBinomial(_ n: Double, _ k: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_binomial(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnBinomial(_ n: Float, _ k: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_binomial_f32(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnPochhammer(_ x: Double, _ n: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_pochhammer(x, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnPochhammer(_ x: Float, _ n: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_pochhammer_f32(x, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaIncC(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_c(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func betaIncC(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_c_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTCdf(_ df: Double, _ t: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_cdf(df, t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func studentTCdf(_ df: Float, _ t: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_cdf_f32(df, t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fCdf(_ d1: Double, _ d2: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_cdf(d1, d2, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fCdf(_ d1: Float, _ d2: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_cdf_f32(d1, d2, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fSf(_ d1: Double, _ d2: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_sf(d1, d2, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fSf(_ d1: Float, _ d2: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_sf_f32(d1, d2, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomialCdf(_ k: Double, _ n: Double, _ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_cdf(k, n, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func binomialCdf(_ k: Float, _ n: Float, _ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_cdf_f32(k, n, p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEn(_ n: UInt32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_en(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEn(_ n: UInt32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_en_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintE1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_e1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintE1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_e1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func polygamma(_ n: UInt32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polygamma(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func polygamma(_ n: UInt32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polygamma_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hurwitzZeta(_ s: Double, _ q: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta(s, q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hurwitzZeta(_ s: Float, _ q: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta_f32(s, q, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zeta(_ s: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zeta(_ s: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_f32(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zetac(_ s: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zetac(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zetac(_ s: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zetac_f32(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dilog(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dilog(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dilog(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dilog_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletEta(_ s: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_eta(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletEta(_ s: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_eta_f32(s, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveH0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveH0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveH1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveH1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveL0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveL0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveL1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func struveL1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJ0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJ0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJ1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJ1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselY0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselY0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselY1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselY1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI0e(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i0e(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI0e(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i0e_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI1e(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i1e(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselI1e(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i1e_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK0e(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k0e(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK0e(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k0e_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK1e(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k1e(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselK1e(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k1e_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_ai(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_ai_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAip(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aip(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAip(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aip_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bi(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bi_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBip(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bip(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBip(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bip_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAie(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aie(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAie(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aie_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAipe(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aipe(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyAipe(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_aipe_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBie(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bie(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBie(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bie_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBipe(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bipe(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyBipe(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_bipe_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJn(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_jn(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJn(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_jn_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYn(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_yn(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYn(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_yn_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselIn(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_in(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselIn(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_in_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselIne(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_ine(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselIne(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_ine_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKn(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_kn(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKn(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_kn_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKne(_ n: Int32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_kne(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKne(_ n: Int32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_kne_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sphericalBesselJ(_ n: UInt32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_spherical_bessel_j(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sphericalBesselJ(_ n: UInt32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_spherical_bessel_j_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sphericalBesselY(_ n: UInt32, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_spherical_bessel_y(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sphericalBesselY(_ n: UInt32, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_spherical_bessel_y_f32(n, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airy(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airy(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyScaled(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_scaled(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func airyScaled(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_airy_scaled_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp1f1(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp1f1(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp1f1Regularized(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1_regularized(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp1f1Regularized(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1_regularized_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyperu(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyperu(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyperu(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyperu_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnHyp1f1(_ a: Double, _ b: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_hyp1f1(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lnHyp1f1(_ a: Float, _ b: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_hyp1f1_f32(a, b, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp2f1(_ a: Double, _ b: Double, _ c: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp2f1(a, b, c, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp2f1(_ a: Float, _ b: Float, _ c: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp2f1_f32(a, b, c, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp2f1Regularized(_ a: Double, _ b: Double, _ c: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp2f1_regularized(a, b, c, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hyp2f1Regularized(_ a: Float, _ b: Float, _ c: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp2f1_regularized_f32(a, b, c, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func polylog(_ s: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polylog(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func polylog(_ s: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polylog_f32(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDirac(_ s: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDirac(_ s: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_f32(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracMinusHalf(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_minus_half(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracMinusHalf(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_minus_half_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracHalf(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_half(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracHalf(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_half_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracThreeHalves(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_three_halves(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fermiDiracThreeHalves(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_three_halves_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func boseEinstein(_ s: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bose_einstein(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func boseEinstein(_ s: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bose_einstein_f32(s, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func wrightOmega(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func wrightOmega(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0Prime(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_prime(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0Prime(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_prime_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1Prime(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_prime(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1Prime(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_prime_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func wrightOmegaPrime(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega_prime(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func wrightOmegaPrime(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega_prime_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0Branch(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_branch(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0Branch(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_branch_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1Branch(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_branch(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1Branch(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_branch_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0PrimeBranch(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_prime_branch(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertW0PrimeBranch(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_prime_branch_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1PrimeBranch(_ p: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_prime_branch(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func lambertWm1PrimeBranch(_ p: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_prime_branch_f32(p, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func faddeevaW(_ re: Double, _ im: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_faddeeva_w(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func faddeevaW(_ re: Float, _ im: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_faddeeva_w_f32(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfComplex(_ re: Double, _ im: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_complex(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfComplex(_ re: Float, _ im: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_complex_f32(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcComplex(_ re: Double, _ im: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_complex(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfcComplex(_ re: Float, _ im: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_complex_f32(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfiComplex(_ re: Double, _ im: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi_complex(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func erfiComplex(_ re: Float, _ im: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi_complex_f32(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfile(_ x: Double, _ sigma: Double, _ gamma: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfile(_ x: Float, _ sigma: Float, _ gamma: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_f32(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDx(_ x: Double, _ sigma: Double, _ gamma: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dx(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDx(_ x: Float, _ sigma: Float, _ gamma: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dx_f32(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDsigma(_ x: Double, _ sigma: Double, _ gamma: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dsigma(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDsigma(_ x: Float, _ sigma: Float, _ gamma: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dsigma_f32(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDgamma(_ x: Double, _ sigma: Double, _ gamma: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dgamma(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func voigtProfileDgamma(_ x: Float, _ sigma: Float, _ gamma: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_dgamma_f32(x, sigma, gamma, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelC(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_c(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelC(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_c_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelS(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_s(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelS(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_s_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelF(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_f(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelF(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_f_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelG(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_g(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnelG(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_g_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinIntegral(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinIntegral(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinIntegralSi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral_si(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinIntegralSi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral_si_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosIntegral(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosIntegral(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosIntegralCin(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral_cin(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func cosIntegralCin(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral_cin_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinhIntegral(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinh_integral(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func sinhIntegral(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinh_integral_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func coshIntegral(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosh_integral(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func coshIntegral(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosh_integral_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigIntegralF(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trig_integral_f(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigIntegralF(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trig_integral_f_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigIntegralG(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trig_integral_g(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func trigIntegralG(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trig_integral_g_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEin(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ein(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEin(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ein_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEi(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEi(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEiScaled(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_scaled(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func expintEiScaled(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_scaled_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logIntegral(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logIntegral(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logIntegralOffset(_ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_offset(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func logIntegralOffset(_ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_offset_f32(x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func fresnel(_ x: Double) throws -> FresnelResult {
        var rmOut0 = Double.zero
        var rmOut1 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel(x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return FresnelResult(outA: rmOut0, outB: rmOut1)
    }

    public static func fresnel(_ x: Float) throws -> FresnelResultFloat {
        var rmOut0 = Float.zero
        var rmOut1 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_f32(x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return FresnelResultFloat(outA: rmOut0, outB: rmOut1)
    }

    public static func sinCosIntegral(_ x: Double) throws -> SinCosIntegralResult {
        var rmOut0 = Double.zero
        var rmOut1 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_cos_integral(x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return SinCosIntegralResult(outA: rmOut0, outB: rmOut1)
    }

    public static func sinCosIntegral(_ x: Float) throws -> SinCosIntegralResultFloat {
        var rmOut0 = Float.zero
        var rmOut1 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_cos_integral_f32(x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return SinCosIntegralResultFloat(outA: rmOut0, outB: rmOut1)
    }

    public static func zetaComplex(_ re: Double, _ im: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_complex(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zetaComplex(_ re: Float, _ im: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_complex_f32(re, im, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hurwitzZetaComplex(_ re: Double, _ im: Double, _ a: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta_complex(re, im, a, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hurwitzZetaComplex(_ re: Float, _ im: Float, _ a: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta_complex_f32(re, im, a, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func riemannSiegelTheta(_ t: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_riemann_siegel_theta(t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func riemannSiegelTheta(_ t: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_riemann_siegel_theta_f32(t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hardyZ(_ t: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hardy_z(t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func hardyZ(_ t: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hardy_z_f32(t, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gramPoint(_ n: Int32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gram_point(n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func gramPointFloat(_ n: Int32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gram_point_f32(n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zetaZero(_ n: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_zero(n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func zetaZeroFloat(_ n: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_zero_f32(n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func stieltjesGamma(_ k: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_stieltjes_gamma(k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func stieltjesGammaFloat(_ k: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_stieltjes_gamma_f32(k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletL(_ re: Double, _ im: Double, _ q: UInt32, _ n: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_l(re, im, q, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletL(_ re: Float, _ im: Float, _ q: UInt32, _ n: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_l_f32(re, im, q, n, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletCharacterValue(_ q: UInt32, _ n: UInt32, _ m: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_character_value(q, n, m, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func dirichletCharacterValueFloat(_ q: UInt32, _ n: UInt32, _ m: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_character_value_f32(q, n, m, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJNu(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_nu(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJNu(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_nu_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYNu(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_nu(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYNu(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_nu_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselINu(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselINu(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKNu(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKNu(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselINuScaled(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_scaled(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselINuScaled(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_scaled_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKNuScaled(_ nu: Double, _ x: Double) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_scaled(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselKNuScaled(_ nu: Float, _ x: Float) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_scaled_f32(nu, x, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJyNu(_ nu: Double, _ x: Double) throws -> BesselJyNuResult {
        var rmOut0 = Double.zero
        var rmOut1 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_jy_nu(nu, x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return BesselJyNuResult(outA: rmOut0, outB: rmOut1)
    }

    public static func besselJyNu(_ nu: Float, _ x: Float) throws -> BesselJyNuResultFloat {
        var rmOut0 = Float.zero
        var rmOut1 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_jy_nu_f32(nu, x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return BesselJyNuResultFloat(outA: rmOut0, outB: rmOut1)
    }

    public static func besselIkNu(_ nu: Double, _ x: Double) throws -> BesselIkNuResult {
        var rmOut0 = Double.zero
        var rmOut1 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_ik_nu(nu, x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return BesselIkNuResult(outA: rmOut0, outB: rmOut1)
    }

    public static func besselIkNu(_ nu: Float, _ x: Float) throws -> BesselIkNuResultFloat {
        var rmOut0 = Float.zero
        var rmOut1 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_ik_nu_f32(nu, x, &rmOut0, &rmOut1, &rmDetail)
        try check(rmCode, rmDetail)
        return BesselIkNuResultFloat(outA: rmOut0, outB: rmOut1)
    }

    public static func besselJZero(_ n: UInt32, _ k: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_zero(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJZeroFloat(_ n: UInt32, _ k: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_zero_f32(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYZero(_ n: UInt32, _ k: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_zero(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselYZeroFloat(_ n: UInt32, _ k: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_zero_f32(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJPrimeZero(_ n: UInt32, _ k: UInt32) throws -> Double {
        var rmOut0 = Double.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_prime_zero(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }

    public static func besselJPrimeZeroFloat(_ n: UInt32, _ k: UInt32) throws -> Float {
        var rmOut0 = Float.zero
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_prime_zero_f32(n, k, &rmOut0, &rmDetail)
        try check(rmCode, rmDetail)
        return rmOut0
    }
}
