// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to write it again.

package com.ricemath.special.kotlin

import com.ricemath.special.BulkResult
import com.ricemath.special.BulkStatistics
import com.ricemath.special.Measured
import com.ricemath.special.MeasuredResult
import com.ricemath.special.Special as JavaSpecial

/**
 * Real special functions. Each function calls the Java class `Special`.
 * Arguments and results have no unit. A failed call throws `SpecialException`.
 * Use the argument names, for example `Special.beta(a = 2.0, b = 3.0)`.
 */
object Special {
    /**
     * The number of functions in the bulk catalogue.
     * @return the number of valid ids
     */
    fun functionCount(): Int =
        JavaSpecial.functionCount()

    /**
     * The C name of a bulk function.
     * @param function an id from 0 through functionCount() - 1
     * @return the function name
     * @throws SpecialException if the id is outside the catalogue
     */
    fun functionName(function: Int): String =
        JavaSpecial.functionName(function)

    /**
     * Return the C library version.
     * @return version string
     *
     * C functions: `rm_special_version`
     */
    fun version(): String =
        JavaSpecial.version()

    /**
     * Decode an existing C error code.
     * @param code C error code
     * @return error kind, or OK for success
     */
    fun errorKind(code: Int): com.ricemath.special.SpecialException.Kind =
        JavaSpecial.errorKind(code)

    /**
     * Give the C name of an error kind.
     * @param code C error code
     * @return static C kind name, copied into a Java string
     *
     * C functions: `rm_special_error_kind_name`
     */
    fun errorKindName(code: Int): String =
        JavaSpecial.errorKindName(code)

    /**
     * Calculate `gamma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma`
     */
    fun gamma(x: Double): Double =
        JavaSpecial.gamma(x)

    /**
     * Calculate `gamma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_f32`
     */
    fun gamma(x: Float): Float =
        JavaSpecial.gamma(x)

    /**
     * Calculate `ln_gamma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_gamma`
     */
    fun lnGamma(x: Double): Double =
        JavaSpecial.lnGamma(x)

    /**
     * Calculate `ln_gamma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_gamma_f32`
     */
    fun lnGamma(x: Float): Float =
        JavaSpecial.lnGamma(x)

    /**
     * Calculate `gamma_sign` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_sign`
     */
    fun gammaSign(x: Double): Double =
        JavaSpecial.gammaSign(x)

    /**
     * Calculate `gamma_sign` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_sign_f32`
     */
    fun gammaSign(x: Float): Float =
        JavaSpecial.gammaSign(x)

    /**
     * Calculate `digamma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_digamma`
     */
    fun digamma(x: Double): Double =
        JavaSpecial.digamma(x)

    /**
     * Calculate `digamma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_digamma_f32`
     */
    fun digamma(x: Float): Float =
        JavaSpecial.digamma(x)

    /**
     * Calculate `trigamma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trigamma`
     */
    fun trigamma(x: Double): Double =
        JavaSpecial.trigamma(x)

    /**
     * Calculate `trigamma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trigamma_f32`
     */
    fun trigamma(x: Float): Float =
        JavaSpecial.trigamma(x)

    /**
     * Calculate `erf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf`
     */
    fun erf(x: Double): Double =
        JavaSpecial.erf(x)

    /**
     * Calculate `erf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf_f32`
     */
    fun erf(x: Float): Float =
        JavaSpecial.erf(x)

    /**
     * Calculate `erfc` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc`
     */
    fun erfc(x: Double): Double =
        JavaSpecial.erfc(x)

    /**
     * Calculate `erfc` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc_f32`
     */
    fun erfc(x: Float): Float =
        JavaSpecial.erfc(x)

    /**
     * Calculate `erfcx` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfcx`
     */
    fun erfcx(x: Double): Double =
        JavaSpecial.erfcx(x)

    /**
     * Calculate `erfcx` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfcx_f32`
     */
    fun erfcx(x: Float): Float =
        JavaSpecial.erfcx(x)

    /**
     * Calculate `dawson` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dawson`
     */
    fun dawson(x: Double): Double =
        JavaSpecial.dawson(x)

    /**
     * Calculate `dawson` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dawson_f32`
     */
    fun dawson(x: Float): Float =
        JavaSpecial.dawson(x)

    /**
     * Calculate `erf_inv` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf_inv`
     */
    fun erfInv(p: Double): Double =
        JavaSpecial.erfInv(p)

    /**
     * Calculate `erf_inv` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf_inv_f32`
     */
    fun erfInv(p: Float): Float =
        JavaSpecial.erfInv(p)

    /**
     * Calculate `erfc_inv` in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc_inv`
     */
    fun erfcInv(q: Double): Double =
        JavaSpecial.erfcInv(q)

    /**
     * Calculate `erfc_inv` in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc_inv_f32`
     */
    fun erfcInv(q: Float): Float =
        JavaSpecial.erfcInv(q)

    /**
     * Calculate `beta` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta`
     */
    fun beta(a: Double, b: Double): Double =
        JavaSpecial.beta(a, b)

    /**
     * Calculate `beta` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_f32`
     */
    fun beta(a: Float, b: Float): Float =
        JavaSpecial.beta(a, b)

    /**
     * Calculate `ln_beta` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_beta`
     */
    fun lnBeta(a: Double, b: Double): Double =
        JavaSpecial.lnBeta(a, b)

    /**
     * Calculate `ln_beta` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_beta_f32`
     */
    fun lnBeta(a: Float, b: Float): Float =
        JavaSpecial.lnBeta(a, b)

    /**
     * Calculate `gamma_ratio` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_ratio`
     */
    fun gammaRatio(a: Double, b: Double): Double =
        JavaSpecial.gammaRatio(a, b)

    /**
     * Calculate `gamma_ratio` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_ratio_f32`
     */
    fun gammaRatio(a: Float, b: Float): Float =
        JavaSpecial.gammaRatio(a, b)

    /**
     * Calculate `pochhammer` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_pochhammer`
     */
    fun pochhammer(x: Double, n: Double): Double =
        JavaSpecial.pochhammer(x, n)

    /**
     * Calculate `pochhammer` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_pochhammer_f32`
     */
    fun pochhammer(x: Float, n: Float): Float =
        JavaSpecial.pochhammer(x, n)

    /**
     * Calculate `gamma_p` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_p`
     */
    fun gammaP(a: Double, x: Double): Double =
        JavaSpecial.gammaP(a, x)

    /**
     * Calculate `gamma_p` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_p_f32`
     */
    fun gammaP(a: Float, x: Float): Float =
        JavaSpecial.gammaP(a, x)

    /**
     * Calculate `gamma_q` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_q`
     */
    fun gammaQ(a: Double, x: Double): Double =
        JavaSpecial.gammaQ(a, x)

    /**
     * Calculate `gamma_q` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_q_f32`
     */
    fun gammaQ(a: Float, x: Float): Float =
        JavaSpecial.gammaQ(a, x)

    /**
     * Calculate `gamma_p_inv` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_p_inv`
     */
    fun gammaPInv(a: Double, p: Double): Double =
        JavaSpecial.gammaPInv(a, p)

    /**
     * Calculate `gamma_p_inv` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_p_inv_f32`
     */
    fun gammaPInv(a: Float, p: Float): Float =
        JavaSpecial.gammaPInv(a, p)

    /**
     * Calculate `gamma_q_inv` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_q_inv`
     */
    fun gammaQInv(a: Double, q: Double): Double =
        JavaSpecial.gammaQInv(a, q)

    /**
     * Calculate `gamma_q_inv` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_q_inv_f32`
     */
    fun gammaQInv(a: Float, q: Float): Float =
        JavaSpecial.gammaQInv(a, q)

    /**
     * Calculate `beta_inc` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc`
     */
    fun betaInc(a: Double, b: Double, x: Double): Double =
        JavaSpecial.betaInc(a, b, x)

    /**
     * Calculate `beta_inc` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc_f32`
     */
    fun betaInc(a: Float, b: Float, x: Float): Float =
        JavaSpecial.betaInc(a, b, x)

    /**
     * Calculate `beta_inc_inv` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc_inv`
     */
    fun betaIncInv(a: Double, b: Double, p: Double): Double =
        JavaSpecial.betaIncInv(a, b, p)

    /**
     * Calculate `beta_inc_inv` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc_inv_f32`
     */
    fun betaIncInv(a: Float, b: Float, p: Float): Float =
        JavaSpecial.betaIncInv(a, b, p)

    /**
     * Calculate `chi2_cdf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi2_cdf`
     */
    fun chi2Cdf(x: Double, k: Double): Double =
        JavaSpecial.chi2Cdf(x, k)

    /**
     * Calculate `chi2_cdf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi2_cdf_f32`
     */
    fun chi2Cdf(x: Float, k: Float): Float =
        JavaSpecial.chi2Cdf(x, k)

    /**
     * Calculate `chi2_sf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi2_sf`
     */
    fun chi2Sf(x: Double, k: Double): Double =
        JavaSpecial.chi2Sf(x, k)

    /**
     * Calculate `chi2_sf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi2_sf_f32`
     */
    fun chi2Sf(x: Float, k: Float): Float =
        JavaSpecial.chi2Sf(x, k)

    /**
     * Calculate `chi_square_quantile` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi_square_quantile`
     */
    fun chiSquareQuantile(p: Double, k: Double): Double =
        JavaSpecial.chiSquareQuantile(p, k)

    /**
     * Calculate `chi_square_quantile` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi_square_quantile_f32`
     */
    fun chiSquareQuantile(p: Float, k: Float): Float =
        JavaSpecial.chiSquareQuantile(p, k)

    /**
     * Calculate `chi_square_quantile_upper` in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi_square_quantile_upper`
     */
    fun chiSquareQuantileUpper(q: Double, k: Double): Double =
        JavaSpecial.chiSquareQuantileUpper(q, k)

    /**
     * Calculate `chi_square_quantile_upper` in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_chi_square_quantile_upper_f32`
     */
    fun chiSquareQuantileUpper(q: Float, k: Float): Float =
        JavaSpecial.chiSquareQuantileUpper(q, k)

    /**
     * Calculate `poisson_cdf` in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_poisson_cdf`
     */
    fun poissonCdf(k: Double, mean: Double): Double =
        JavaSpecial.poissonCdf(k, mean)

    /**
     * Calculate `poisson_cdf` in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_poisson_cdf_f32`
     */
    fun poissonCdf(k: Float, mean: Float): Float =
        JavaSpecial.poissonCdf(k, mean)

    /**
     * Calculate `poisson_sf` in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_poisson_sf`
     */
    fun poissonSf(k: Double, mean: Double): Double =
        JavaSpecial.poissonSf(k, mean)

    /**
     * Calculate `poisson_sf` in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_poisson_sf_f32`
     */
    fun poissonSf(k: Float, mean: Float): Float =
        JavaSpecial.poissonSf(k, mean)

    /**
     * Calculate `student_t_sf` in double precision.
     * @param t finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_sf`
     */
    fun studentTSf(t: Double, df: Double): Double =
        JavaSpecial.studentTSf(t, df)

    /**
     * Calculate `student_t_sf` in float precision.
     * @param t finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_sf_f32`
     */
    fun studentTSf(t: Float, df: Float): Float =
        JavaSpecial.studentTSf(t, df)

    /**
     * Calculate `student_t_ppf` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_ppf`
     */
    fun studentTPpf(p: Double, df: Double): Double =
        JavaSpecial.studentTPpf(p, df)

    /**
     * Calculate `student_t_ppf` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_ppf_f32`
     */
    fun studentTPpf(p: Float, df: Float): Float =
        JavaSpecial.studentTPpf(p, df)

    /**
     * Calculate `student_t_two_sided_quantile` in double precision.
     * @param confidence finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_two_sided_quantile`
     */
    fun studentTTwoSidedQuantile(confidence: Double, df: Double): Double =
        JavaSpecial.studentTTwoSidedQuantile(confidence, df)

    /**
     * Calculate `student_t_two_sided_quantile` in float precision.
     * @param confidence finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_two_sided_quantile_f32`
     */
    fun studentTTwoSidedQuantile(confidence: Float, df: Float): Float =
        JavaSpecial.studentTTwoSidedQuantile(confidence, df)

    /**
     * Calculate `gamma_dist_cdf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_cdf`
     */
    fun gammaDistCdf(x: Double, shape: Double, scale: Double): Double =
        JavaSpecial.gammaDistCdf(x, shape, scale)

    /**
     * Calculate `gamma_dist_cdf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_cdf_f32`
     */
    fun gammaDistCdf(x: Float, shape: Float, scale: Float): Float =
        JavaSpecial.gammaDistCdf(x, shape, scale)

    /**
     * Calculate `gamma_dist_sf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_sf`
     */
    fun gammaDistSf(x: Double, shape: Double, scale: Double): Double =
        JavaSpecial.gammaDistSf(x, shape, scale)

    /**
     * Calculate `gamma_dist_sf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_sf_f32`
     */
    fun gammaDistSf(x: Float, shape: Float, scale: Float): Float =
        JavaSpecial.gammaDistSf(x, shape, scale)

    /**
     * Calculate `gamma_dist_quantile` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_quantile`
     */
    fun gammaDistQuantile(p: Double, shape: Double, scale: Double): Double =
        JavaSpecial.gammaDistQuantile(p, shape, scale)

    /**
     * Calculate `gamma_dist_quantile` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gamma_dist_quantile_f32`
     */
    fun gammaDistQuantile(p: Float, shape: Float, scale: Float): Float =
        JavaSpecial.gammaDistQuantile(p, shape, scale)

    /**
     * Calculate `f_quantile` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_quantile`
     */
    fun fQuantile(p: Double, d1: Double, d2: Double): Double =
        JavaSpecial.fQuantile(p, d1, d2)

    /**
     * Calculate `f_quantile` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_quantile_f32`
     */
    fun fQuantile(p: Float, d1: Float, d2: Float): Float =
        JavaSpecial.fQuantile(p, d1, d2)

    /**
     * Calculate `f_quantile_upper` in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_quantile_upper`
     */
    fun fQuantileUpper(q: Double, d1: Double, d2: Double): Double =
        JavaSpecial.fQuantileUpper(q, d1, d2)

    /**
     * Calculate `f_quantile_upper` in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_quantile_upper_f32`
     */
    fun fQuantileUpper(q: Float, d1: Float, d2: Float): Float =
        JavaSpecial.fQuantileUpper(q, d1, d2)

    /**
     * Calculate `binomial_sf` in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial_sf`
     */
    fun binomialSf(k: Double, n: Double, p: Double): Double =
        JavaSpecial.binomialSf(k, n, p)

    /**
     * Calculate `binomial_sf` in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial_sf_f32`
     */
    fun binomialSf(k: Float, n: Float, p: Float): Float =
        JavaSpecial.binomialSf(k, n, p)

    /**
     * Calculate `neg_binomial_cdf` in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param r finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_neg_binomial_cdf`
     */
    fun negBinomialCdf(k: Double, r: Double, p: Double): Double =
        JavaSpecial.negBinomialCdf(k, r, p)

    /**
     * Calculate `neg_binomial_cdf` in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param r finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_neg_binomial_cdf_f32`
     */
    fun negBinomialCdf(k: Float, r: Float, p: Float): Float =
        JavaSpecial.negBinomialCdf(k, r, p)

    /**
     * Calculate `erfi` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfi`
     */
    fun erfi(x: Double): Double =
        JavaSpecial.erfi(x)

    /**
     * Calculate `erfi` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfi_f32`
     */
    fun erfi(x: Float): Float =
        JavaSpecial.erfi(x)

    /**
     * Calculate `ln_erfc` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_erfc`
     */
    fun lnErfc(x: Double): Double =
        JavaSpecial.lnErfc(x)

    /**
     * Calculate `ln_erfc` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_erfc_f32`
     */
    fun lnErfc(x: Float): Float =
        JavaSpecial.lnErfc(x)

    /**
     * Calculate `normal_cdf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_cdf`
     */
    fun normalCdf(x: Double): Double =
        JavaSpecial.normalCdf(x)

    /**
     * Calculate `normal_cdf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_cdf_f32`
     */
    fun normalCdf(x: Float): Float =
        JavaSpecial.normalCdf(x)

    /**
     * Calculate `ln_normal_cdf` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_normal_cdf`
     */
    fun lnNormalCdf(x: Double): Double =
        JavaSpecial.lnNormalCdf(x)

    /**
     * Calculate `ln_normal_cdf` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_normal_cdf_f32`
     */
    fun lnNormalCdf(x: Float): Float =
        JavaSpecial.lnNormalCdf(x)

    /**
     * Calculate `normal_quantile` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_quantile`
     */
    fun normalQuantile(p: Double): Double =
        JavaSpecial.normalQuantile(p)

    /**
     * Calculate `normal_quantile` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_quantile_f32`
     */
    fun normalQuantile(p: Float): Float =
        JavaSpecial.normalQuantile(p)

    /**
     * Calculate `normal_quantile_upper` in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_quantile_upper`
     */
    fun normalQuantileUpper(q: Double): Double =
        JavaSpecial.normalQuantileUpper(q)

    /**
     * Calculate `normal_quantile_upper` in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_normal_quantile_upper_f32`
     */
    fun normalQuantileUpper(q: Float): Float =
        JavaSpecial.normalQuantileUpper(q)

    /**
     * Calculate `ln_normal_quantile` in double precision.
     * @param ln_p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_normal_quantile`
     */
    fun lnNormalQuantile(ln_p: Double): Double =
        JavaSpecial.lnNormalQuantile(ln_p)

    /**
     * Calculate `ln_normal_quantile` in float precision.
     * @param ln_p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_normal_quantile_f32`
     */
    fun lnNormalQuantile(ln_p: Float): Float =
        JavaSpecial.lnNormalQuantile(ln_p)

    /**
     * Calculate `binomial` in double precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial`
     */
    fun binomial(n: Double, k: Double): Double =
        JavaSpecial.binomial(n, k)

    /**
     * Calculate `binomial` in float precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial_f32`
     */
    fun binomial(n: Float, k: Float): Float =
        JavaSpecial.binomial(n, k)

    /**
     * Calculate `ln_binomial` in double precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_binomial`
     */
    fun lnBinomial(n: Double, k: Double): Double =
        JavaSpecial.lnBinomial(n, k)

    /**
     * Calculate `ln_binomial` in float precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_binomial_f32`
     */
    fun lnBinomial(n: Float, k: Float): Float =
        JavaSpecial.lnBinomial(n, k)

    /**
     * Calculate `ln_pochhammer` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_pochhammer`
     */
    fun lnPochhammer(x: Double, n: Double): Double =
        JavaSpecial.lnPochhammer(x, n)

    /**
     * Calculate `ln_pochhammer` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_pochhammer_f32`
     */
    fun lnPochhammer(x: Float, n: Float): Float =
        JavaSpecial.lnPochhammer(x, n)

    /**
     * Calculate `beta_inc_c` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc_c`
     */
    fun betaIncC(a: Double, b: Double, x: Double): Double =
        JavaSpecial.betaIncC(a, b, x)

    /**
     * Calculate `beta_inc_c` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_beta_inc_c_f32`
     */
    fun betaIncC(a: Float, b: Float, x: Float): Float =
        JavaSpecial.betaIncC(a, b, x)

    /**
     * Calculate `student_t_cdf` in double precision.
     * @param df finite, dimensionless argument; see the user page for its domain
     * @param t finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_cdf`
     */
    fun studentTCdf(df: Double, t: Double): Double =
        JavaSpecial.studentTCdf(df, t)

    /**
     * Calculate `student_t_cdf` in float precision.
     * @param df finite, dimensionless argument; see the user page for its domain
     * @param t finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_student_t_cdf_f32`
     */
    fun studentTCdf(df: Float, t: Float): Float =
        JavaSpecial.studentTCdf(df, t)

    /**
     * Calculate `f_cdf` in double precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_cdf`
     */
    fun fCdf(d1: Double, d2: Double, x: Double): Double =
        JavaSpecial.fCdf(d1, d2, x)

    /**
     * Calculate `f_cdf` in float precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_cdf_f32`
     */
    fun fCdf(d1: Float, d2: Float, x: Float): Float =
        JavaSpecial.fCdf(d1, d2, x)

    /**
     * Calculate `f_sf` in double precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_sf`
     */
    fun fSf(d1: Double, d2: Double, x: Double): Double =
        JavaSpecial.fSf(d1, d2, x)

    /**
     * Calculate `f_sf` in float precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_f_sf_f32`
     */
    fun fSf(d1: Float, d2: Float, x: Float): Float =
        JavaSpecial.fSf(d1, d2, x)

    /**
     * Calculate `binomial_cdf` in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial_cdf`
     */
    fun binomialCdf(k: Double, n: Double, p: Double): Double =
        JavaSpecial.binomialCdf(k, n, p)

    /**
     * Calculate `binomial_cdf` in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_binomial_cdf_f32`
     */
    fun binomialCdf(k: Float, n: Float, p: Float): Float =
        JavaSpecial.binomialCdf(k, n, p)

    /**
     * Calculate `expint_en` in double precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_en`
     */
    fun expintEn(n: Long, x: Double): Double =
        JavaSpecial.expintEn(n, x)

    /**
     * Calculate `expint_en` in float precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_en_f32`
     */
    fun expintEn(n: Long, x: Float): Float =
        JavaSpecial.expintEn(n, x)

    /**
     * Calculate `expint_e1` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_e1`
     */
    fun expintE1(x: Double): Double =
        JavaSpecial.expintE1(x)

    /**
     * Calculate `expint_e1` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_e1_f32`
     */
    fun expintE1(x: Float): Float =
        JavaSpecial.expintE1(x)

    /**
     * Calculate `polygamma` in double precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_polygamma`
     */
    fun polygamma(n: Long, x: Double): Double =
        JavaSpecial.polygamma(n, x)

    /**
     * Calculate `polygamma` in float precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_polygamma_f32`
     */
    fun polygamma(n: Long, x: Float): Float =
        JavaSpecial.polygamma(n, x)

    /**
     * Calculate `hurwitz_zeta` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hurwitz_zeta`
     */
    fun hurwitzZeta(s: Double, q: Double): Double =
        JavaSpecial.hurwitzZeta(s, q)

    /**
     * Calculate `hurwitz_zeta` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hurwitz_zeta_f32`
     */
    fun hurwitzZeta(s: Float, q: Float): Float =
        JavaSpecial.hurwitzZeta(s, q)

    /**
     * Calculate `zeta` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta`
     */
    fun zeta(s: Double): Double =
        JavaSpecial.zeta(s)

    /**
     * Calculate `zeta` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta_f32`
     */
    fun zeta(s: Float): Float =
        JavaSpecial.zeta(s)

    /**
     * Calculate `zetac` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zetac`
     */
    fun zetac(s: Double): Double =
        JavaSpecial.zetac(s)

    /**
     * Calculate `zetac` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zetac_f32`
     */
    fun zetac(s: Float): Float =
        JavaSpecial.zetac(s)

    /**
     * Calculate `dilog` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dilog`
     */
    fun dilog(x: Double): Double =
        JavaSpecial.dilog(x)

    /**
     * Calculate `dilog` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dilog_f32`
     */
    fun dilog(x: Float): Float =
        JavaSpecial.dilog(x)

    /**
     * Calculate `dirichlet_eta` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_eta`
     */
    fun dirichletEta(s: Double): Double =
        JavaSpecial.dirichletEta(s)

    /**
     * Calculate `dirichlet_eta` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_eta_f32`
     */
    fun dirichletEta(s: Float): Float =
        JavaSpecial.dirichletEta(s)

    /**
     * Calculate `struve_h0` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_h0`
     */
    fun struveH0(x: Double): Double =
        JavaSpecial.struveH0(x)

    /**
     * Calculate `struve_h0` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_h0_f32`
     */
    fun struveH0(x: Float): Float =
        JavaSpecial.struveH0(x)

    /**
     * Calculate `struve_h1` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_h1`
     */
    fun struveH1(x: Double): Double =
        JavaSpecial.struveH1(x)

    /**
     * Calculate `struve_h1` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_h1_f32`
     */
    fun struveH1(x: Float): Float =
        JavaSpecial.struveH1(x)

    /**
     * Calculate `struve_l0` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_l0`
     */
    fun struveL0(x: Double): Double =
        JavaSpecial.struveL0(x)

    /**
     * Calculate `struve_l0` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_l0_f32`
     */
    fun struveL0(x: Float): Float =
        JavaSpecial.struveL0(x)

    /**
     * Calculate `struve_l1` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_l1`
     */
    fun struveL1(x: Double): Double =
        JavaSpecial.struveL1(x)

    /**
     * Calculate `struve_l1` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_struve_l1_f32`
     */
    fun struveL1(x: Float): Float =
        JavaSpecial.struveL1(x)

    /**
     * Propagates uncertainty through gamma, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_propagate`
     */
    fun gammaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through lnGamma, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_ln_gamma_propagate`
     */
    fun lnGammaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.lnGammaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through digamma, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_digamma_propagate`
     */
    fun digammaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.digammaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through trigamma, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_trigamma_propagate`
     */
    fun trigammaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.trigammaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through erf, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_erf_propagate`
     */
    fun erfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.erfPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through erfc, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_erfc_propagate`
     */
    fun erfcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.erfcPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through erfcx, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_erfcx_propagate`
     */
    fun erfcxPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.erfcxPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through dawson, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_dawson_propagate`
     */
    fun dawsonPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.dawsonPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through erfInv, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_erf_inv_propagate`
     */
    fun erfInvPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.erfInvPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through erfcInv, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_erfc_inv_propagate`
     */
    fun erfcInvPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.erfcInvPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through beta, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_beta_propagate`
     */
    fun betaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.betaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through lnBeta, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_ln_beta_propagate`
     */
    fun lnBetaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.lnBetaPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through gammaRatio, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_ratio_propagate`
     */
    fun gammaRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaRatioPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through pochhammer, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_pochhammer_propagate`
     */
    fun pochhammerPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.pochhammerPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through gammaP, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_p_propagate`
     */
    fun gammaPPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaPPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through gammaQ, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_q_propagate`
     */
    fun gammaQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaQPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through gammaPInv, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_p_inv_propagate`
     */
    fun gammaPInvPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaPInvPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through gammaQInv, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_gamma_q_inv_propagate`
     */
    fun gammaQInvPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.gammaQInvPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through betaInc, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_beta_inc_propagate`
     */
    fun betaIncPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.betaIncPropagate(values, stdDevs, correlation)

    /**
     * Propagates uncertainty through betaIncInv, with arrays as input.
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     *
     * C functions: `rm_special_beta_inc_inv_propagate`
     */
    fun betaIncInvPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
        JavaSpecial.betaIncInvPropagate(values, stdDevs, correlation)

    /**
     * Calculates `gamma` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_propagate`
     */
    fun gamma(x: Measured): MeasuredResult =
        JavaSpecial.gamma(x)

    /**
     * Calculates `lnGamma` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_gamma_propagate`
     */
    fun lnGamma(x: Measured): MeasuredResult =
        JavaSpecial.lnGamma(x)

    /**
     * Calculates `digamma` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_digamma_propagate`
     */
    fun digamma(x: Measured): MeasuredResult =
        JavaSpecial.digamma(x)

    /**
     * Calculates `trigamma` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_trigamma_propagate`
     */
    fun trigamma(x: Measured): MeasuredResult =
        JavaSpecial.trigamma(x)

    /**
     * Calculates `erf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erf_propagate`
     */
    fun erf(x: Measured): MeasuredResult =
        JavaSpecial.erf(x)

    /**
     * Calculates `erfc` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erfc_propagate`
     */
    fun erfc(x: Measured): MeasuredResult =
        JavaSpecial.erfc(x)

    /**
     * Calculates `erfcx` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erfcx_propagate`
     */
    fun erfcx(x: Measured): MeasuredResult =
        JavaSpecial.erfcx(x)

    /**
     * Calculates `dawson` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_dawson_propagate`
     */
    fun dawson(x: Measured): MeasuredResult =
        JavaSpecial.dawson(x)

    /**
     * Calculates `erfInv` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erf_inv_propagate`
     */
    fun erfInv(p: Measured): MeasuredResult =
        JavaSpecial.erfInv(p)

    /**
     * Calculates `erfcInv` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erfc_inv_propagate`
     */
    fun erfcInv(q: Measured): MeasuredResult =
        JavaSpecial.erfcInv(q)

    /**
     * Calculates `beta` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_beta_propagate`
     */
    fun beta(a: Measured, b: Measured): MeasuredResult =
        JavaSpecial.beta(a, b)

    /**
     * Calculates `lnBeta` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_beta_propagate`
     */
    fun lnBeta(a: Measured, b: Measured): MeasuredResult =
        JavaSpecial.lnBeta(a, b)

    /**
     * Calculates `gammaRatio` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_ratio_propagate`
     */
    fun gammaRatio(a: Measured, b: Measured): MeasuredResult =
        JavaSpecial.gammaRatio(a, b)

    /**
     * Calculates `pochhammer` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param n the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_pochhammer_propagate`
     */
    fun pochhammer(x: Measured, n: Measured): MeasuredResult =
        JavaSpecial.pochhammer(x, n)

    /**
     * Calculates `gammaP` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_p_propagate`
     */
    fun gammaP(a: Measured, x: Measured): MeasuredResult =
        JavaSpecial.gammaP(a, x)

    /**
     * Calculates `gammaQ` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_q_propagate`
     */
    fun gammaQ(a: Measured, x: Measured): MeasuredResult =
        JavaSpecial.gammaQ(a, x)

    /**
     * Calculates `gammaPInv` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_p_inv_propagate`
     */
    fun gammaPInv(a: Measured, p: Measured): MeasuredResult =
        JavaSpecial.gammaPInv(a, p)

    /**
     * Calculates `gammaQInv` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_gamma_q_inv_propagate`
     */
    fun gammaQInv(a: Measured, q: Measured): MeasuredResult =
        JavaSpecial.gammaQInv(a, q)

    /**
     * Calculates `betaInc` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_beta_inc_propagate`
     */
    fun betaInc(a: Measured, b: Measured, x: Measured): MeasuredResult =
        JavaSpecial.betaInc(a, b, x)

    /**
     * Calculates `betaIncInv` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_beta_inc_inv_propagate`
     */
    fun betaIncInv(a: Measured, b: Measured, p: Measured): MeasuredResult =
        JavaSpecial.betaIncInv(a, b, p)

    /**
     * Calculates `erfi` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_erfi_u`
     */
    fun erfi(x: Measured): MeasuredResult =
        JavaSpecial.erfi(x)

    /**
     * Calculates `lnErfc` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_erfc_u`
     */
    fun lnErfc(x: Measured): MeasuredResult =
        JavaSpecial.lnErfc(x)

    /**
     * Calculates `normalCdf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_normal_cdf_u`
     */
    fun normalCdf(x: Measured): MeasuredResult =
        JavaSpecial.normalCdf(x)

    /**
     * Calculates `lnNormalCdf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_normal_cdf_u`
     */
    fun lnNormalCdf(x: Measured): MeasuredResult =
        JavaSpecial.lnNormalCdf(x)

    /**
     * Calculates `normalQuantile` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_normal_quantile_u`
     */
    fun normalQuantile(p: Measured): MeasuredResult =
        JavaSpecial.normalQuantile(p)

    /**
     * Calculates `normalQuantileUpper` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_normal_quantile_upper_u`
     */
    fun normalQuantileUpper(q: Measured): MeasuredResult =
        JavaSpecial.normalQuantileUpper(q)

    /**
     * Calculates `lnNormalQuantile` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param lnP the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_normal_quantile_u`
     */
    fun lnNormalQuantile(lnP: Measured): MeasuredResult =
        JavaSpecial.lnNormalQuantile(lnP)

    /**
     * Calculates `binomial` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n the measured argument
     * @param k the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_binomial_u`
     */
    fun binomial(n: Measured, k: Measured): MeasuredResult =
        JavaSpecial.binomial(n, k)

    /**
     * Calculates `lnBinomial` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n the measured argument
     * @param k the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_binomial_u`
     */
    fun lnBinomial(n: Measured, k: Measured): MeasuredResult =
        JavaSpecial.lnBinomial(n, k)

    /**
     * Calculates `lnPochhammer` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param n the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_ln_pochhammer_u`
     */
    fun lnPochhammer(x: Measured, n: Measured): MeasuredResult =
        JavaSpecial.lnPochhammer(x, n)

    /**
     * Calculates `betaIncC` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_beta_inc_c_u`
     */
    fun betaIncC(a: Measured, b: Measured, x: Measured): MeasuredResult =
        JavaSpecial.betaIncC(a, b, x)

    /**
     * Calculates `studentTCdf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param df the measured argument
     * @param t the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_student_t_cdf_u`
     */
    fun studentTCdf(df: Measured, t: Measured): MeasuredResult =
        JavaSpecial.studentTCdf(df, t)

    /**
     * Calculates `fCdf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param d1 the measured argument
     * @param d2 the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_f_cdf_u`
     */
    fun fCdf(d1: Measured, d2: Measured, x: Measured): MeasuredResult =
        JavaSpecial.fCdf(d1, d2, x)

    /**
     * Calculates `fSf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param d1 the measured argument
     * @param d2 the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_f_sf_u`
     */
    fun fSf(d1: Measured, d2: Measured, x: Measured): MeasuredResult =
        JavaSpecial.fSf(d1, d2, x)

    /**
     * Calculates `binomialCdf` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param k the measured argument
     * @param n the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_binomial_cdf_u`
     */
    fun binomialCdf(k: Measured, n: Measured, p: Measured): MeasuredResult =
        JavaSpecial.binomialCdf(k, n, p)

    /**
     * Calculates `expintEn` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n unsigned 32-bit order, exact
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expint_en_u`
     */
    fun expintEn(n: Long, x: Measured): MeasuredResult =
        JavaSpecial.expintEn(n, x)

    /**
     * Calculates `expintE1` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expint_e1_u`
     */
    fun expintE1(x: Measured): MeasuredResult =
        JavaSpecial.expintE1(x)

    /**
     * Calculates `polygamma` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n unsigned 32-bit order, exact
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_polygamma_u`
     */
    fun polygamma(n: Long, x: Measured): MeasuredResult =
        JavaSpecial.polygamma(n, x)

    /**
     * Calculates `hurwitzZeta` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_hurwitz_zeta_u`
     */
    fun hurwitzZeta(s: Measured, q: Measured): MeasuredResult =
        JavaSpecial.hurwitzZeta(s, q)

    /**
     * Calculates `zeta` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_zeta_u`
     */
    fun zeta(s: Measured): MeasuredResult =
        JavaSpecial.zeta(s)

    /**
     * Calculates `zetac` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_zetac_u`
     */
    fun zetac(s: Measured): MeasuredResult =
        JavaSpecial.zetac(s)

    /**
     * Calculates `dilog` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_dilog_u`
     */
    fun dilog(x: Measured): MeasuredResult =
        JavaSpecial.dilog(x)

    /**
     * Calculates `dirichletEta` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_dirichlet_eta_u`
     */
    fun dirichletEta(s: Measured): MeasuredResult =
        JavaSpecial.dirichletEta(s)

    /**
     * Calculates `struveH0` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_struve_h0_u`
     */
    fun struveH0(x: Measured): MeasuredResult =
        JavaSpecial.struveH0(x)

    /**
     * Calculates `struveH1` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_struve_h1_u`
     */
    fun struveH1(x: Measured): MeasuredResult =
        JavaSpecial.struveH1(x)

    /**
     * Calculates `struveL0` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_struve_l0_u`
     */
    fun struveL0(x: Measured): MeasuredResult =
        JavaSpecial.struveL0(x)

    /**
     * Calculates `struveL1` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_struve_l1_u`
     */
    fun struveL1(x: Measured): MeasuredResult =
        JavaSpecial.struveL1(x)

    /**
     * Calculate `bessel_j0` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j0`
     */
    fun besselJ0(x: Double): Double =
        JavaSpecial.besselJ0(x)

    /**
     * Calculate `bessel_j0` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j0_f32`
     */
    fun besselJ0(x: Float): Float =
        JavaSpecial.besselJ0(x)

    /**
     * Calculate `bessel_j1` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j1`
     */
    fun besselJ1(x: Double): Double =
        JavaSpecial.besselJ1(x)

    /**
     * Calculate `bessel_j1` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j1_f32`
     */
    fun besselJ1(x: Float): Float =
        JavaSpecial.besselJ1(x)

    /**
     * Calculate `bessel_y0` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y0`
     */
    fun besselY0(x: Double): Double =
        JavaSpecial.besselY0(x)

    /**
     * Calculate `bessel_y0` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y0_f32`
     */
    fun besselY0(x: Float): Float =
        JavaSpecial.besselY0(x)

    /**
     * Calculate `bessel_y1` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y1`
     */
    fun besselY1(x: Double): Double =
        JavaSpecial.besselY1(x)

    /**
     * Calculate `bessel_y1` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y1_f32`
     */
    fun besselY1(x: Float): Float =
        JavaSpecial.besselY1(x)

    /**
     * Calculate `bessel_i0` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i0`
     */
    fun besselI0(x: Double): Double =
        JavaSpecial.besselI0(x)

    /**
     * Calculate `bessel_i0` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i0_f32`
     */
    fun besselI0(x: Float): Float =
        JavaSpecial.besselI0(x)

    /**
     * Calculate `bessel_i1` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i1`
     */
    fun besselI1(x: Double): Double =
        JavaSpecial.besselI1(x)

    /**
     * Calculate `bessel_i1` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i1_f32`
     */
    fun besselI1(x: Float): Float =
        JavaSpecial.besselI1(x)

    /**
     * Calculate `bessel_i0e` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i0e`
     */
    fun besselI0e(x: Double): Double =
        JavaSpecial.besselI0e(x)

    /**
     * Calculate `bessel_i0e` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i0e_f32`
     */
    fun besselI0e(x: Float): Float =
        JavaSpecial.besselI0e(x)

    /**
     * Calculate `bessel_i1e` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i1e`
     */
    fun besselI1e(x: Double): Double =
        JavaSpecial.besselI1e(x)

    /**
     * Calculate `bessel_i1e` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i1e_f32`
     */
    fun besselI1e(x: Float): Float =
        JavaSpecial.besselI1e(x)

    /**
     * Calculate `bessel_k0` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k0`
     */
    fun besselK0(x: Double): Double =
        JavaSpecial.besselK0(x)

    /**
     * Calculate `bessel_k0` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k0_f32`
     */
    fun besselK0(x: Float): Float =
        JavaSpecial.besselK0(x)

    /**
     * Calculate `bessel_k1` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k1`
     */
    fun besselK1(x: Double): Double =
        JavaSpecial.besselK1(x)

    /**
     * Calculate `bessel_k1` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k1_f32`
     */
    fun besselK1(x: Float): Float =
        JavaSpecial.besselK1(x)

    /**
     * Calculate `bessel_k0e` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k0e`
     */
    fun besselK0e(x: Double): Double =
        JavaSpecial.besselK0e(x)

    /**
     * Calculate `bessel_k0e` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k0e_f32`
     */
    fun besselK0e(x: Float): Float =
        JavaSpecial.besselK0e(x)

    /**
     * Calculate `bessel_k1e` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k1e`
     */
    fun besselK1e(x: Double): Double =
        JavaSpecial.besselK1e(x)

    /**
     * Calculate `bessel_k1e` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k1e_f32`
     */
    fun besselK1e(x: Float): Float =
        JavaSpecial.besselK1e(x)

    /**
     * Calculate `airy_ai` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_ai`
     */
    fun airyAi(x: Double): Double =
        JavaSpecial.airyAi(x)

    /**
     * Calculate `airy_ai` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_ai_f32`
     */
    fun airyAi(x: Float): Float =
        JavaSpecial.airyAi(x)

    /**
     * Calculate `airy_aip` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aip`
     */
    fun airyAip(x: Double): Double =
        JavaSpecial.airyAip(x)

    /**
     * Calculate `airy_aip` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aip_f32`
     */
    fun airyAip(x: Float): Float =
        JavaSpecial.airyAip(x)

    /**
     * Calculate `airy_bi` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bi`
     */
    fun airyBi(x: Double): Double =
        JavaSpecial.airyBi(x)

    /**
     * Calculate `airy_bi` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bi_f32`
     */
    fun airyBi(x: Float): Float =
        JavaSpecial.airyBi(x)

    /**
     * Calculate `airy_bip` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bip`
     */
    fun airyBip(x: Double): Double =
        JavaSpecial.airyBip(x)

    /**
     * Calculate `airy_bip` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bip_f32`
     */
    fun airyBip(x: Float): Float =
        JavaSpecial.airyBip(x)

    /**
     * Calculate `airy_aie` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aie`
     */
    fun airyAie(x: Double): Double =
        JavaSpecial.airyAie(x)

    /**
     * Calculate `airy_aie` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aie_f32`
     */
    fun airyAie(x: Float): Float =
        JavaSpecial.airyAie(x)

    /**
     * Calculate `airy_aipe` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aipe`
     */
    fun airyAipe(x: Double): Double =
        JavaSpecial.airyAipe(x)

    /**
     * Calculate `airy_aipe` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aipe_f32`
     */
    fun airyAipe(x: Float): Float =
        JavaSpecial.airyAipe(x)

    /**
     * Calculate `airy_bie` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bie`
     */
    fun airyBie(x: Double): Double =
        JavaSpecial.airyBie(x)

    /**
     * Calculate `airy_bie` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bie_f32`
     */
    fun airyBie(x: Float): Float =
        JavaSpecial.airyBie(x)

    /**
     * Calculate `airy_bipe` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bipe`
     */
    fun airyBipe(x: Double): Double =
        JavaSpecial.airyBipe(x)

    /**
     * Calculate `airy_bipe` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bipe_f32`
     */
    fun airyBipe(x: Float): Float =
        JavaSpecial.airyBipe(x)

    /**
     * Calculate `bessel_jn` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_jn`
     */
    fun besselJn(n: Int, x: Double): Double =
        JavaSpecial.besselJn(n, x)

    /**
     * Calculate `bessel_jn` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_jn_f32`
     */
    fun besselJn(n: Int, x: Float): Float =
        JavaSpecial.besselJn(n, x)

    /**
     * Calculate `bessel_yn` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_yn`
     */
    fun besselYn(n: Int, x: Double): Double =
        JavaSpecial.besselYn(n, x)

    /**
     * Calculate `bessel_yn` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_yn_f32`
     */
    fun besselYn(n: Int, x: Float): Float =
        JavaSpecial.besselYn(n, x)

    /**
     * Calculate `bessel_in` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_in`
     */
    fun besselIn(n: Int, x: Double): Double =
        JavaSpecial.besselIn(n, x)

    /**
     * Calculate `bessel_in` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_in_f32`
     */
    fun besselIn(n: Int, x: Float): Float =
        JavaSpecial.besselIn(n, x)

    /**
     * Calculate `bessel_ine` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ine`
     */
    fun besselIne(n: Int, x: Double): Double =
        JavaSpecial.besselIne(n, x)

    /**
     * Calculate `bessel_ine` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ine_f32`
     */
    fun besselIne(n: Int, x: Float): Float =
        JavaSpecial.besselIne(n, x)

    /**
     * Calculate `bessel_kn` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_kn`
     */
    fun besselKn(n: Int, x: Double): Double =
        JavaSpecial.besselKn(n, x)

    /**
     * Calculate `bessel_kn` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_kn_f32`
     */
    fun besselKn(n: Int, x: Float): Float =
        JavaSpecial.besselKn(n, x)

    /**
     * Calculate `bessel_kne` in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_kne`
     */
    fun besselKne(n: Int, x: Double): Double =
        JavaSpecial.besselKne(n, x)

    /**
     * Calculate `bessel_kne` in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_kne_f32`
     */
    fun besselKne(n: Int, x: Float): Float =
        JavaSpecial.besselKne(n, x)

    /**
     * Calculate `spherical_bessel_j` in double precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_spherical_bessel_j`
     */
    fun sphericalBesselJ(n: Long, x: Double): Double =
        JavaSpecial.sphericalBesselJ(n, x)

    /**
     * Calculate `spherical_bessel_j` in float precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_spherical_bessel_j_f32`
     */
    fun sphericalBesselJ(n: Long, x: Float): Float =
        JavaSpecial.sphericalBesselJ(n, x)

    /**
     * Calculate `spherical_bessel_y` in double precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_spherical_bessel_y`
     */
    fun sphericalBesselY(n: Long, x: Double): Double =
        JavaSpecial.sphericalBesselY(n, x)

    /**
     * Calculate `spherical_bessel_y` in float precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_spherical_bessel_y_f32`
     */
    fun sphericalBesselY(n: Long, x: Float): Float =
        JavaSpecial.sphericalBesselY(n, x)

    /**
     * Calculate `bessel_j_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_fill`
     */
    fun besselJFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselJFill(x, count)

    /**
     * Calculate `bessel_j_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_fill_f32`
     */
    fun besselJFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselJFill(x, count)

    /**
     * Calculate `bessel_y_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_fill`
     */
    fun besselYFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselYFill(x, count)

    /**
     * Calculate `bessel_y_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_fill_f32`
     */
    fun besselYFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselYFill(x, count)

    /**
     * Calculate `bessel_i_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_fill`
     */
    fun besselIFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselIFill(x, count)

    /**
     * Calculate `bessel_i_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_fill_f32`
     */
    fun besselIFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselIFill(x, count)

    /**
     * Calculate `bessel_ie_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ie_fill`
     */
    fun besselIeFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselIeFill(x, count)

    /**
     * Calculate `bessel_ie_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ie_fill_f32`
     */
    fun besselIeFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselIeFill(x, count)

    /**
     * Calculate `bessel_k_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_fill`
     */
    fun besselKFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselKFill(x, count)

    /**
     * Calculate `bessel_k_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_fill_f32`
     */
    fun besselKFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselKFill(x, count)

    /**
     * Calculate `bessel_ke_fill` in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ke_fill`
     */
    fun besselKeFill(x: Double, count: Int): DoubleArray =
        JavaSpecial.besselKeFill(x, count)

    /**
     * Calculate `bessel_ke_fill` in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ke_fill_f32`
     */
    fun besselKeFill(x: Float, count: Int): FloatArray =
        JavaSpecial.besselKeFill(x, count)

    /**
     * Calculate `airy` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy`
     */
    fun airy(x: Double): DoubleArray =
        JavaSpecial.airy(x)

    /**
     * Calculate `airy` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_f32`
     */
    fun airy(x: Float): FloatArray =
        JavaSpecial.airy(x)

    /**
     * Calculate `airy_scaled` in double precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_scaled`
     */
    fun airyScaled(x: Double): DoubleArray =
        JavaSpecial.airyScaled(x)

    /**
     * Calculate `airy_scaled` in float precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_scaled_f32`
     */
    fun airyScaled(x: Float): FloatArray =
        JavaSpecial.airyScaled(x)

    /**
     * Calculate `airy_ai_zeros` in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_ai_zeros`
     */
    fun airyAiZeros(out: DoubleArray): DoubleArray =
        JavaSpecial.airyAiZeros(out)

    /**
     * Calculate `airy_ai_zeros` in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_ai_zeros_f32`
     */
    fun airyAiZeros(out: FloatArray): FloatArray =
        JavaSpecial.airyAiZeros(out)

    /**
     * Calculate `airy_aip_zeros` in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aip_zeros`
     */
    fun airyAipZeros(out: DoubleArray): DoubleArray =
        JavaSpecial.airyAipZeros(out)

    /**
     * Calculate `airy_aip_zeros` in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_aip_zeros_f32`
     */
    fun airyAipZeros(out: FloatArray): FloatArray =
        JavaSpecial.airyAipZeros(out)

    /**
     * Calculate `airy_bi_zeros` in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bi_zeros`
     */
    fun airyBiZeros(out: DoubleArray): DoubleArray =
        JavaSpecial.airyBiZeros(out)

    /**
     * Calculate `airy_bi_zeros` in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bi_zeros_f32`
     */
    fun airyBiZeros(out: FloatArray): FloatArray =
        JavaSpecial.airyBiZeros(out)

    /**
     * Calculate `airy_bip_zeros` in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bip_zeros`
     */
    fun airyBipZeros(out: DoubleArray): DoubleArray =
        JavaSpecial.airyBipZeros(out)

    /**
     * Calculate `airy_bip_zeros` in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_airy_bip_zeros_f32`
     */
    fun airyBipZeros(out: FloatArray): FloatArray =
        JavaSpecial.airyBipZeros(out)

    /**
     * Calculate `hyp1f1` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp1f1`
     */
    fun hyp1f1(a: Double, b: Double, x: Double): Double =
        JavaSpecial.hyp1f1(a, b, x)

    /**
     * Calculate `hyp1f1` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp1f1_f32`
     */
    fun hyp1f1(a: Float, b: Float, x: Float): Float =
        JavaSpecial.hyp1f1(a, b, x)

    /**
     * Calculate `hyp1f1_regularized` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp1f1_regularized`
     */
    fun hyp1f1Regularized(a: Double, b: Double, x: Double): Double =
        JavaSpecial.hyp1f1Regularized(a, b, x)

    /**
     * Calculate `hyp1f1_regularized` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp1f1_regularized_f32`
     */
    fun hyp1f1Regularized(a: Float, b: Float, x: Float): Float =
        JavaSpecial.hyp1f1Regularized(a, b, x)

    /**
     * Calculate `hyperu` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyperu`
     */
    fun hyperu(a: Double, b: Double, x: Double): Double =
        JavaSpecial.hyperu(a, b, x)

    /**
     * Calculate `hyperu` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyperu_f32`
     */
    fun hyperu(a: Float, b: Float, x: Float): Float =
        JavaSpecial.hyperu(a, b, x)

    /**
     * Calculate `hyp2f1` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp2f1`
     */
    fun hyp2f1(a: Double, b: Double, c: Double, x: Double): Double =
        JavaSpecial.hyp2f1(a, b, c, x)

    /**
     * Calculate `hyp2f1` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp2f1_f32`
     */
    fun hyp2f1(a: Float, b: Float, c: Float, x: Float): Float =
        JavaSpecial.hyp2f1(a, b, c, x)

    /**
     * Calculate `hyp2f1_regularized` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp2f1_regularized`
     */
    fun hyp2f1Regularized(a: Double, b: Double, c: Double, x: Double): Double =
        JavaSpecial.hyp2f1Regularized(a, b, c, x)

    /**
     * Calculate `hyp2f1_regularized` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hyp2f1_regularized_f32`
     */
    fun hyp2f1Regularized(a: Float, b: Float, c: Float, x: Float): Float =
        JavaSpecial.hyp2f1Regularized(a, b, c, x)

    /**
     * Calculate `polylog` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_polylog`
     */
    fun polylog(s: Double, x: Double): Double =
        JavaSpecial.polylog(s, x)

    /**
     * Calculate `polylog` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_polylog_f32`
     */
    fun polylog(s: Float, x: Float): Float =
        JavaSpecial.polylog(s, x)

    /**
     * Calculate `fermi_dirac` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac`
     */
    fun fermiDirac(s: Double, x: Double): Double =
        JavaSpecial.fermiDirac(s, x)

    /**
     * Calculate `fermi_dirac` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_f32`
     */
    fun fermiDirac(s: Float, x: Float): Float =
        JavaSpecial.fermiDirac(s, x)

    /**
     * Calculate `fermi_dirac_minus_half` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_minus_half`
     */
    fun fermiDiracMinusHalf(x: Double): Double =
        JavaSpecial.fermiDiracMinusHalf(x)

    /**
     * Calculate `fermi_dirac_minus_half` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_minus_half_f32`
     */
    fun fermiDiracMinusHalf(x: Float): Float =
        JavaSpecial.fermiDiracMinusHalf(x)

    /**
     * Calculate `fermi_dirac_half` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_half`
     */
    fun fermiDiracHalf(x: Double): Double =
        JavaSpecial.fermiDiracHalf(x)

    /**
     * Calculate `fermi_dirac_half` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_half_f32`
     */
    fun fermiDiracHalf(x: Float): Float =
        JavaSpecial.fermiDiracHalf(x)

    /**
     * Calculate `fermi_dirac_three_halves` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_three_halves`
     */
    fun fermiDiracThreeHalves(x: Double): Double =
        JavaSpecial.fermiDiracThreeHalves(x)

    /**
     * Calculate `fermi_dirac_three_halves` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fermi_dirac_three_halves_f32`
     */
    fun fermiDiracThreeHalves(x: Float): Float =
        JavaSpecial.fermiDiracThreeHalves(x)

    /**
     * Calculate `bose_einstein` in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bose_einstein`
     */
    fun boseEinstein(s: Double, x: Double): Double =
        JavaSpecial.boseEinstein(s, x)

    /**
     * Calculate `bose_einstein` in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bose_einstein_f32`
     */
    fun boseEinstein(s: Float, x: Float): Float =
        JavaSpecial.boseEinstein(s, x)

    /**
     * Calculate `ln_hyp1f1` in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return the value ln|M| and the sign, in this order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_hyp1f1`
     */
    fun lnHyp1f1(a: Double, b: Double, x: Double): DoubleArray =
        JavaSpecial.lnHyp1f1(a, b, x)

    /**
     * Calculate `ln_hyp1f1` in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return the value ln|M| and the sign, in this order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_ln_hyp1f1_f32`
     */
    fun lnHyp1f1(a: Float, b: Float, x: Float): FloatArray =
        JavaSpecial.lnHyp1f1(a, b, x)

    /**
     * Calculate `lambert_w0` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0`
     */
    fun lambertW0(x: Double): Double =
        JavaSpecial.lambertW0(x)

    /**
     * Calculate `lambert_w0` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_f32`
     */
    fun lambertW0(x: Float): Float =
        JavaSpecial.lambertW0(x)

    /**
     * Calculate `lambert_wm1` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1`
     */
    fun lambertWm1(x: Double): Double =
        JavaSpecial.lambertWm1(x)

    /**
     * Calculate `lambert_wm1` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_f32`
     */
    fun lambertWm1(x: Float): Float =
        JavaSpecial.lambertWm1(x)

    /**
     * Calculate `wright_omega` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_wright_omega`
     */
    fun wrightOmega(x: Double): Double =
        JavaSpecial.wrightOmega(x)

    /**
     * Calculate `wright_omega` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_wright_omega_f32`
     */
    fun wrightOmega(x: Float): Float =
        JavaSpecial.wrightOmega(x)

    /**
     * Calculate `lambert_w0_prime` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_prime`
     */
    fun lambertW0Prime(x: Double): Double =
        JavaSpecial.lambertW0Prime(x)

    /**
     * Calculate `lambert_w0_prime` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_prime_f32`
     */
    fun lambertW0Prime(x: Float): Float =
        JavaSpecial.lambertW0Prime(x)

    /**
     * Calculate `lambert_wm1_prime` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_prime`
     */
    fun lambertWm1Prime(x: Double): Double =
        JavaSpecial.lambertWm1Prime(x)

    /**
     * Calculate `lambert_wm1_prime` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_prime_f32`
     */
    fun lambertWm1Prime(x: Float): Float =
        JavaSpecial.lambertWm1Prime(x)

    /**
     * Calculate `wright_omega_prime` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_wright_omega_prime`
     */
    fun wrightOmegaPrime(x: Double): Double =
        JavaSpecial.wrightOmegaPrime(x)

    /**
     * Calculate `wright_omega_prime` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_wright_omega_prime_f32`
     */
    fun wrightOmegaPrime(x: Float): Float =
        JavaSpecial.wrightOmegaPrime(x)

    /**
     * Calculate `lambert_w0_branch` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_branch`
     */
    fun lambertW0Branch(p: Double): Double =
        JavaSpecial.lambertW0Branch(p)

    /**
     * Calculate `lambert_w0_branch` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_branch_f32`
     */
    fun lambertW0Branch(p: Float): Float =
        JavaSpecial.lambertW0Branch(p)

    /**
     * Calculate `lambert_wm1_branch` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_branch`
     */
    fun lambertWm1Branch(p: Double): Double =
        JavaSpecial.lambertWm1Branch(p)

    /**
     * Calculate `lambert_wm1_branch` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_branch_f32`
     */
    fun lambertWm1Branch(p: Float): Float =
        JavaSpecial.lambertWm1Branch(p)

    /**
     * Calculate `lambert_w0_prime_branch` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_prime_branch`
     */
    fun lambertW0PrimeBranch(p: Double): Double =
        JavaSpecial.lambertW0PrimeBranch(p)

    /**
     * Calculate `lambert_w0_prime_branch` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_w0_prime_branch_f32`
     */
    fun lambertW0PrimeBranch(p: Float): Float =
        JavaSpecial.lambertW0PrimeBranch(p)

    /**
     * Calculate `lambert_wm1_prime_branch` in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_prime_branch`
     */
    fun lambertWm1PrimeBranch(p: Double): Double =
        JavaSpecial.lambertWm1PrimeBranch(p)

    /**
     * Calculate `lambert_wm1_prime_branch` in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_lambert_wm1_prime_branch_f32`
     */
    fun lambertWm1PrimeBranch(p: Float): Float =
        JavaSpecial.lambertWm1PrimeBranch(p)

    /**
     * Calculate `faddeeva_w` in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_faddeeva_w`
     */
    fun faddeevaW(re: Double, im: Double): DoubleArray =
        JavaSpecial.faddeevaW(re, im)

    /**
     * Calculate `faddeeva_w` in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_faddeeva_w_f32`
     */
    fun faddeevaW(re: Float, im: Float): FloatArray =
        JavaSpecial.faddeevaW(re, im)

    /**
     * Calculate `erf_complex` in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf_complex`
     */
    fun erfComplex(re: Double, im: Double): DoubleArray =
        JavaSpecial.erfComplex(re, im)

    /**
     * Calculate `erf_complex` in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erf_complex_f32`
     */
    fun erfComplex(re: Float, im: Float): FloatArray =
        JavaSpecial.erfComplex(re, im)

    /**
     * Calculate `erfc_complex` in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc_complex`
     */
    fun erfcComplex(re: Double, im: Double): DoubleArray =
        JavaSpecial.erfcComplex(re, im)

    /**
     * Calculate `erfc_complex` in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfc_complex_f32`
     */
    fun erfcComplex(re: Float, im: Float): FloatArray =
        JavaSpecial.erfcComplex(re, im)

    /**
     * Calculate `erfi_complex` in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfi_complex`
     */
    fun erfiComplex(re: Double, im: Double): DoubleArray =
        JavaSpecial.erfiComplex(re, im)

    /**
     * Calculate `erfi_complex` in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_erfi_complex_f32`
     */
    fun erfiComplex(re: Float, im: Float): FloatArray =
        JavaSpecial.erfiComplex(re, im)

    /**
     * Calculate `voigt_profile` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile`
     */
    fun voigtProfile(x: Double, sigma: Double, gamma: Double): Double =
        JavaSpecial.voigtProfile(x, sigma, gamma)

    /**
     * Calculate `voigt_profile` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_f32`
     */
    fun voigtProfile(x: Float, sigma: Float, gamma: Float): Float =
        JavaSpecial.voigtProfile(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dx` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dx`
     */
    fun voigtProfileDx(x: Double, sigma: Double, gamma: Double): Double =
        JavaSpecial.voigtProfileDx(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dx` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dx_f32`
     */
    fun voigtProfileDx(x: Float, sigma: Float, gamma: Float): Float =
        JavaSpecial.voigtProfileDx(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dsigma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dsigma`
     */
    fun voigtProfileDsigma(x: Double, sigma: Double, gamma: Double): Double =
        JavaSpecial.voigtProfileDsigma(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dsigma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dsigma_f32`
     */
    fun voigtProfileDsigma(x: Float, sigma: Float, gamma: Float): Float =
        JavaSpecial.voigtProfileDsigma(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dgamma` in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dgamma`
     */
    fun voigtProfileDgamma(x: Double, sigma: Double, gamma: Double): Double =
        JavaSpecial.voigtProfileDgamma(x, sigma, gamma)

    /**
     * Calculate `voigt_profile_dgamma` in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_voigt_profile_dgamma_f32`
     */
    fun voigtProfileDgamma(x: Float, sigma: Float, gamma: Float): Float =
        JavaSpecial.voigtProfileDgamma(x, sigma, gamma)

    /**
     * Calculate `fresnel_c` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_c`
     */
    fun fresnelC(x: Double): Double =
        JavaSpecial.fresnelC(x)

    /**
     * Calculate `fresnel_c` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_c_f32`
     */
    fun fresnelC(x: Float): Float =
        JavaSpecial.fresnelC(x)

    /**
     * Calculate `fresnel_s` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_s`
     */
    fun fresnelS(x: Double): Double =
        JavaSpecial.fresnelS(x)

    /**
     * Calculate `fresnel_s` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_s_f32`
     */
    fun fresnelS(x: Float): Float =
        JavaSpecial.fresnelS(x)

    /**
     * Calculate `fresnel_f` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_f`
     */
    fun fresnelF(x: Double): Double =
        JavaSpecial.fresnelF(x)

    /**
     * Calculate `fresnel_f` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_f_f32`
     */
    fun fresnelF(x: Float): Float =
        JavaSpecial.fresnelF(x)

    /**
     * Calculate `fresnel_g` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_g`
     */
    fun fresnelG(x: Double): Double =
        JavaSpecial.fresnelG(x)

    /**
     * Calculate `fresnel_g` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_g_f32`
     */
    fun fresnelG(x: Float): Float =
        JavaSpecial.fresnelG(x)

    /**
     * Calculate `sin_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_integral`
     */
    fun sinIntegral(x: Double): Double =
        JavaSpecial.sinIntegral(x)

    /**
     * Calculate `sin_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_integral_f32`
     */
    fun sinIntegral(x: Float): Float =
        JavaSpecial.sinIntegral(x)

    /**
     * Calculate `sin_integral_si` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_integral_si`
     */
    fun sinIntegralSi(x: Double): Double =
        JavaSpecial.sinIntegralSi(x)

    /**
     * Calculate `sin_integral_si` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_integral_si_f32`
     */
    fun sinIntegralSi(x: Float): Float =
        JavaSpecial.sinIntegralSi(x)

    /**
     * Calculate `cos_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cos_integral`
     */
    fun cosIntegral(x: Double): Double =
        JavaSpecial.cosIntegral(x)

    /**
     * Calculate `cos_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cos_integral_f32`
     */
    fun cosIntegral(x: Float): Float =
        JavaSpecial.cosIntegral(x)

    /**
     * Calculate `cos_integral_cin` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cos_integral_cin`
     */
    fun cosIntegralCin(x: Double): Double =
        JavaSpecial.cosIntegralCin(x)

    /**
     * Calculate `cos_integral_cin` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cos_integral_cin_f32`
     */
    fun cosIntegralCin(x: Float): Float =
        JavaSpecial.cosIntegralCin(x)

    /**
     * Calculate `sinh_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sinh_integral`
     */
    fun sinhIntegral(x: Double): Double =
        JavaSpecial.sinhIntegral(x)

    /**
     * Calculate `sinh_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sinh_integral_f32`
     */
    fun sinhIntegral(x: Float): Float =
        JavaSpecial.sinhIntegral(x)

    /**
     * Calculate `cosh_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cosh_integral`
     */
    fun coshIntegral(x: Double): Double =
        JavaSpecial.coshIntegral(x)

    /**
     * Calculate `cosh_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_cosh_integral_f32`
     */
    fun coshIntegral(x: Float): Float =
        JavaSpecial.coshIntegral(x)

    /**
     * Calculate `trig_integral_f` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trig_integral_f`
     */
    fun trigIntegralF(x: Double): Double =
        JavaSpecial.trigIntegralF(x)

    /**
     * Calculate `trig_integral_f` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trig_integral_f_f32`
     */
    fun trigIntegralF(x: Float): Float =
        JavaSpecial.trigIntegralF(x)

    /**
     * Calculate `trig_integral_g` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trig_integral_g`
     */
    fun trigIntegralG(x: Double): Double =
        JavaSpecial.trigIntegralG(x)

    /**
     * Calculate `trig_integral_g` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_trig_integral_g_f32`
     */
    fun trigIntegralG(x: Float): Float =
        JavaSpecial.trigIntegralG(x)

    /**
     * Calculate `expint_ein` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ein`
     */
    fun expintEin(x: Double): Double =
        JavaSpecial.expintEin(x)

    /**
     * Calculate `expint_ein` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ein_f32`
     */
    fun expintEin(x: Float): Float =
        JavaSpecial.expintEin(x)

    /**
     * Calculate `expint_ei` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ei`
     */
    fun expintEi(x: Double): Double =
        JavaSpecial.expintEi(x)

    /**
     * Calculate `expint_ei` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ei_f32`
     */
    fun expintEi(x: Float): Float =
        JavaSpecial.expintEi(x)

    /**
     * Calculate `expint_ei_scaled` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ei_scaled`
     */
    fun expintEiScaled(x: Double): Double =
        JavaSpecial.expintEiScaled(x)

    /**
     * Calculate `expint_ei_scaled` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_expint_ei_scaled_f32`
     */
    fun expintEiScaled(x: Float): Float =
        JavaSpecial.expintEiScaled(x)

    /**
     * Calculate `log_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_log_integral`
     */
    fun logIntegral(x: Double): Double =
        JavaSpecial.logIntegral(x)

    /**
     * Calculate `log_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_log_integral_f32`
     */
    fun logIntegral(x: Float): Float =
        JavaSpecial.logIntegral(x)

    /**
     * Calculate `log_integral_offset` in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_log_integral_offset`
     */
    fun logIntegralOffset(x: Double): Double =
        JavaSpecial.logIntegralOffset(x)

    /**
     * Calculate `log_integral_offset` in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_log_integral_offset_f32`
     */
    fun logIntegralOffset(x: Float): Float =
        JavaSpecial.logIntegralOffset(x)

    /**
     * Calculate `fresnel` in double precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel`
     */
    fun fresnel(x: Double): DoubleArray =
        JavaSpecial.fresnel(x)

    /**
     * Calculate `fresnel` in float precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_fresnel_f32`
     */
    fun fresnel(x: Float): FloatArray =
        JavaSpecial.fresnel(x)

    /**
     * Calculate `sin_cos_integral` in double precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_cos_integral`
     */
    fun sinCosIntegral(x: Double): DoubleArray =
        JavaSpecial.sinCosIntegral(x)

    /**
     * Calculate `sin_cos_integral` in float precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_sin_cos_integral_f32`
     */
    fun sinCosIntegral(x: Float): FloatArray =
        JavaSpecial.sinCosIntegral(x)

    /**
     * Calculate `log1pexp` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1pexp`
     */
    fun log1pexp(x: Double): Double =
        JavaSpecial.log1pexp(x)

    /**
     * Calculate `log1pexp` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1pexp_f32`
     */
    fun log1pexp(x: Float): Float =
        JavaSpecial.log1pexp(x)

    /**
     * Calculate `log1mexp` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1mexp`
     */
    fun log1mexp(x: Double): Double =
        JavaSpecial.log1mexp(x)

    /**
     * Calculate `log1mexp` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1mexp_f32`
     */
    fun log1mexp(x: Float): Float =
        JavaSpecial.log1mexp(x)

    /**
     * Calculate `logaddexp` in double precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logaddexp`
     */
    fun logaddexp(a: Double, b: Double): Double =
        JavaSpecial.logaddexp(a, b)

    /**
     * Calculate `logaddexp` in float precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logaddexp_f32`
     */
    fun logaddexp(a: Float, b: Float): Float =
        JavaSpecial.logaddexp(a, b)

    /**
     * Calculate `logsubexp` in double precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsubexp`
     */
    fun logsubexp(a: Double, b: Double): Double =
        JavaSpecial.logsubexp(a, b)

    /**
     * Calculate `logsubexp` in float precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsubexp_f32`
     */
    fun logsubexp(a: Float, b: Float): Float =
        JavaSpecial.logsubexp(a, b)

    /**
     * Calculate `logit` in double precision.
     * @param p real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logit`
     */
    fun logit(p: Double): Double =
        JavaSpecial.logit(p)

    /**
     * Calculate `logit` in float precision.
     * @param p real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logit_f32`
     */
    fun logit(p: Float): Float =
        JavaSpecial.logit(p)

    /**
     * Calculate `expit` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_expit`
     */
    fun expit(x: Double): Double =
        JavaSpecial.expit(x)

    /**
     * Calculate `expit` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_expit_f32`
     */
    fun expit(x: Float): Float =
        JavaSpecial.expit(x)

    /**
     * Calculate `log_expit` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log_expit`
     */
    fun logExpit(x: Double): Double =
        JavaSpecial.logExpit(x)

    /**
     * Calculate `log_expit` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log_expit_f32`
     */
    fun logExpit(x: Float): Float =
        JavaSpecial.logExpit(x)

    /**
     * Calculate `xlogy` in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_xlogy`
     */
    fun xlogy(x: Double, y: Double): Double =
        JavaSpecial.xlogy(x, y)

    /**
     * Calculate `xlogy` in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_xlogy_f32`
     */
    fun xlogy(x: Float, y: Float): Float =
        JavaSpecial.xlogy(x, y)

    /**
     * Calculate `xlog1py` in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_xlog1py`
     */
    fun xlog1py(x: Double, y: Double): Double =
        JavaSpecial.xlog1py(x, y)

    /**
     * Calculate `xlog1py` in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_xlog1py_f32`
     */
    fun xlog1py(x: Float, y: Float): Float =
        JavaSpecial.xlog1py(x, y)

    /**
     * Calculate `entr` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_entr`
     */
    fun entr(x: Double): Double =
        JavaSpecial.entr(x)

    /**
     * Calculate `entr` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_entr_f32`
     */
    fun entr(x: Float): Float =
        JavaSpecial.entr(x)

    /**
     * Calculate `rel_entr` in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_rel_entr`
     */
    fun relEntr(x: Double, y: Double): Double =
        JavaSpecial.relEntr(x, y)

    /**
     * Calculate `rel_entr` in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_rel_entr_f32`
     */
    fun relEntr(x: Float, y: Float): Float =
        JavaSpecial.relEntr(x, y)

    /**
     * Calculate `sinc` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sinc`
     */
    fun sinc(x: Double): Double =
        JavaSpecial.sinc(x)

    /**
     * Calculate `sinc` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sinc_f32`
     */
    fun sinc(x: Float): Float =
        JavaSpecial.sinc(x)

    /**
     * Calculate `sinc_pi` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sinc_pi`
     */
    fun sincPi(x: Double): Double =
        JavaSpecial.sincPi(x)

    /**
     * Calculate `sinc_pi` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sinc_pi_f32`
     */
    fun sincPi(x: Float): Float =
        JavaSpecial.sincPi(x)

    /**
     * Calculate `cosm1` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_cosm1`
     */
    fun cosm1(x: Double): Double =
        JavaSpecial.cosm1(x)

    /**
     * Calculate `cosm1` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_cosm1_f32`
     */
    fun cosm1(x: Float): Float =
        JavaSpecial.cosm1(x)

    /**
     * Calculate `exprel` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_exprel`
     */
    fun exprel(x: Double): Double =
        JavaSpecial.exprel(x)

    /**
     * Calculate `exprel` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_exprel_f32`
     */
    fun exprel(x: Float): Float =
        JavaSpecial.exprel(x)

    /**
     * Calculate `powm1` in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_powm1`
     */
    fun powm1(x: Double, y: Double): Double =
        JavaSpecial.powm1(x, y)

    /**
     * Calculate `powm1` in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_powm1_f32`
     */
    fun powm1(x: Float, y: Float): Float =
        JavaSpecial.powm1(x, y)

    /**
     * Calculate `sqrt1pm1` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sqrt1pm1`
     */
    fun sqrt1pm1(x: Double): Double =
        JavaSpecial.sqrt1pm1(x)

    /**
     * Calculate `sqrt1pm1` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_sqrt1pm1_f32`
     */
    fun sqrt1pm1(x: Float): Float =
        JavaSpecial.sqrt1pm1(x)

    /**
     * Calculate `log1pmx` in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1pmx`
     */
    fun log1pmx(x: Double): Double =
        JavaSpecial.log1pmx(x)

    /**
     * Calculate `log1pmx` in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_log1pmx_f32`
     */
    fun log1pmx(x: Float): Float =
        JavaSpecial.log1pmx(x)

    /**
     * Calculate `hypot3` in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @param z real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_hypot3`
     */
    fun hypot3(x: Double, y: Double, z: Double): Double =
        JavaSpecial.hypot3(x, y, z)

    /**
     * Calculate `hypot3` in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @param z real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_hypot3_f32`
     */
    fun hypot3(x: Float, y: Float, z: Float): Float =
        JavaSpecial.hypot3(x, y, z)

    /**
     * Calculate `logsumexp`: ln of the sum of e^x, without overflow.
     * @param x the values; an empty array gives negative infinity
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsumexp`
     */
    fun logsumexp(x: DoubleArray): Double =
        JavaSpecial.logsumexp(x)

    /**
     * Calculate `logsumexp_weighted`: ln|sum(w e^x)| and the sign of the sum.
     * @param x the exponents
     * @param w the weights, as many as x
     * @return an array of two values: the log of the absolute value, and the sign
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsumexp_weighted`
     */
    fun logsumexpWeighted(x: DoubleArray, w: DoubleArray): DoubleArray =
        JavaSpecial.logsumexpWeighted(x, w)

    /**
     * Calculate `logsumexp`: ln of the sum of e^x, without overflow.
     * @param x the values; an empty array gives negative infinity
     * @return function value
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsumexp_f32`
     */
    fun logsumexp(x: FloatArray): Float =
        JavaSpecial.logsumexp(x)

    /**
     * Calculate `logsumexp_weighted`: ln|sum(w e^x)| and the sign of the sum.
     * @param x the exponents
     * @param w the weights, as many as x
     * @return an array of two values: the log of the absolute value, and the sign
     * @throws SpecialException if the C library rejects an input
     *
     * C functions: `rm_special_logsumexp_weighted_f32`
     */
    fun logsumexpWeighted(x: FloatArray, w: FloatArray): FloatArray =
        JavaSpecial.logsumexpWeighted(x, w)

    /**
     * Calculate `bessel_j_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_nu`
     */
    fun besselJNu(nu: Double, x: Double): Double =
        JavaSpecial.besselJNu(nu, x)

    /**
     * Calculate `bessel_j_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_nu_f32`
     */
    fun besselJNu(nu: Float, x: Float): Float =
        JavaSpecial.besselJNu(nu, x)

    /**
     * Calculate `bessel_y_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_nu`
     */
    fun besselYNu(nu: Double, x: Double): Double =
        JavaSpecial.besselYNu(nu, x)

    /**
     * Calculate `bessel_y_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_nu_f32`
     */
    fun besselYNu(nu: Float, x: Float): Float =
        JavaSpecial.besselYNu(nu, x)

    /**
     * Calculate `bessel_i_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_nu`
     */
    fun besselINu(nu: Double, x: Double): Double =
        JavaSpecial.besselINu(nu, x)

    /**
     * Calculate `bessel_i_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_nu_f32`
     */
    fun besselINu(nu: Float, x: Float): Float =
        JavaSpecial.besselINu(nu, x)

    /**
     * Calculate `bessel_k_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_nu`
     */
    fun besselKNu(nu: Double, x: Double): Double =
        JavaSpecial.besselKNu(nu, x)

    /**
     * Calculate `bessel_k_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_nu_f32`
     */
    fun besselKNu(nu: Float, x: Float): Float =
        JavaSpecial.besselKNu(nu, x)

    /**
     * Calculate `bessel_i_nu_scaled` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_nu_scaled`
     */
    fun besselINuScaled(nu: Double, x: Double): Double =
        JavaSpecial.besselINuScaled(nu, x)

    /**
     * Calculate `bessel_i_nu_scaled` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_i_nu_scaled_f32`
     */
    fun besselINuScaled(nu: Float, x: Float): Float =
        JavaSpecial.besselINuScaled(nu, x)

    /**
     * Calculate `bessel_k_nu_scaled` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_nu_scaled`
     */
    fun besselKNuScaled(nu: Double, x: Double): Double =
        JavaSpecial.besselKNuScaled(nu, x)

    /**
     * Calculate `bessel_k_nu_scaled` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_k_nu_scaled_f32`
     */
    fun besselKNuScaled(nu: Float, x: Float): Float =
        JavaSpecial.besselKNuScaled(nu, x)

    /**
     * Calculate `bessel_jy_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_jy_nu`
     */
    fun besselJyNu(nu: Double, x: Double): DoubleArray =
        JavaSpecial.besselJyNu(nu, x)

    /**
     * Calculate `bessel_jy_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_jy_nu_f32`
     */
    fun besselJyNu(nu: Float, x: Float): FloatArray =
        JavaSpecial.besselJyNu(nu, x)

    /**
     * Calculate `bessel_ik_nu` in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ik_nu`
     */
    fun besselIkNu(nu: Double, x: Double): DoubleArray =
        JavaSpecial.besselIkNu(nu, x)

    /**
     * Calculate `bessel_ik_nu` in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_ik_nu_f32`
     */
    fun besselIkNu(nu: Float, x: Float): FloatArray =
        JavaSpecial.besselIkNu(nu, x)

    /**
     * Calculate `bessel_j_zero` in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_zero`
     */
    fun besselJZero(n: Long, k: Long): Double =
        JavaSpecial.besselJZero(n, k)

    /**
     * Calculate `bessel_j_zero` in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_zero_f32`
     */
    fun besselJZeroF32(n: Long, k: Long): Float =
        JavaSpecial.besselJZeroF32(n, k)

    /**
     * Calculate `bessel_y_zero` in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_zero`
     */
    fun besselYZero(n: Long, k: Long): Double =
        JavaSpecial.besselYZero(n, k)

    /**
     * Calculate `bessel_y_zero` in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_y_zero_f32`
     */
    fun besselYZeroF32(n: Long, k: Long): Float =
        JavaSpecial.besselYZeroF32(n, k)

    /**
     * Calculate `bessel_j_prime_zero` in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_prime_zero`
     */
    fun besselJPrimeZero(n: Long, k: Long): Double =
        JavaSpecial.besselJPrimeZero(n, k)

    /**
     * Calculate `bessel_j_prime_zero` in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_prime_zero_f32`
     */
    fun besselJPrimeZeroF32(n: Long, k: Long): Float =
        JavaSpecial.besselJPrimeZeroF32(n, k)

    /**
     * Calculate `bessel_j_zeros` in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_zeros`
     */
    fun besselJZeros(n: Long, out: DoubleArray): DoubleArray =
        JavaSpecial.besselJZeros(n, out)

    /**
     * Calculate `bessel_j_zeros` in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_bessel_j_zeros_f32`
     */
    fun besselJZeros(n: Long, out: FloatArray): FloatArray =
        JavaSpecial.besselJZeros(n, out)

    /**
     * Calculate `zeta_complex` in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta_complex`
     */
    fun zetaComplex(re: Double, im: Double): DoubleArray =
        JavaSpecial.zetaComplex(re, im)

    /**
     * Calculate `zeta_complex` in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta_complex_f32`
     */
    fun zetaComplex(re: Float, im: Float): FloatArray =
        JavaSpecial.zetaComplex(re, im)

    /**
     * Calculate `hurwitz_zeta_complex` in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param a finite shift, greater than 0
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hurwitz_zeta_complex`
     */
    fun hurwitzZetaComplex(re: Double, im: Double, a: Double): DoubleArray =
        JavaSpecial.hurwitzZetaComplex(re, im, a)

    /**
     * Calculate `hurwitz_zeta_complex` in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param a finite shift, greater than 0
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hurwitz_zeta_complex_f32`
     */
    fun hurwitzZetaComplex(re: Float, im: Float, a: Float): FloatArray =
        JavaSpecial.hurwitzZetaComplex(re, im, a)

    /**
     * Calculate `riemann_siegel_theta` in double precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_riemann_siegel_theta`
     */
    fun riemannSiegelTheta(t: Double): Double =
        JavaSpecial.riemannSiegelTheta(t)

    /**
     * Calculate `riemann_siegel_theta` in float precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_riemann_siegel_theta_f32`
     */
    fun riemannSiegelTheta(t: Float): Float =
        JavaSpecial.riemannSiegelTheta(t)

    /**
     * Calculate `hardy_z` in double precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hardy_z`
     */
    fun hardyZ(t: Double): Double =
        JavaSpecial.hardyZ(t)

    /**
     * Calculate `hardy_z` in float precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_hardy_z_f32`
     */
    fun hardyZ(t: Float): Float =
        JavaSpecial.hardyZ(t)

    /**
     * Calculate `gram_point` in double precision.
     * @param n index of the Gram point, from -1 upward
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gram_point`
     */
    fun gramPoint(n: Int): Double =
        JavaSpecial.gramPoint(n)

    /**
     * Calculate `gram_point` in float precision.
     * @param n index of the Gram point, from -1 upward
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_gram_point_f32`
     */
    fun gramPointFloat(n: Int): Float =
        JavaSpecial.gramPointFloat(n)

    /**
     * Calculate `zeta_zero` in double precision.
     * @param n unsigned 32-bit index of the zero, from 1
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta_zero`
     */
    fun zetaZero(n: Long): Double =
        JavaSpecial.zetaZero(n)

    /**
     * Calculate `zeta_zero` in float precision.
     * @param n unsigned 32-bit index of the zero, from 1
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_zeta_zero_f32`
     */
    fun zetaZeroFloat(n: Long): Float =
        JavaSpecial.zetaZeroFloat(n)

    /**
     * Calculate `stieltjes_gamma` in double precision.
     * @param k unsigned 32-bit order, from 0
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_stieltjes_gamma`
     */
    fun stieltjesGamma(k: Long): Double =
        JavaSpecial.stieltjesGamma(k)

    /**
     * Calculate `stieltjes_gamma` in float precision.
     * @param k unsigned 32-bit order, from 0
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_stieltjes_gamma_f32`
     */
    fun stieltjesGammaFloat(k: Long): Float =
        JavaSpecial.stieltjesGammaFloat(k)

    /**
     * Calculate `dirichlet_l` in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_l`
     */
    fun dirichletL(re: Double, im: Double, q: Long, n: Long): DoubleArray =
        JavaSpecial.dirichletL(re, im, q, n)

    /**
     * Calculate `dirichlet_character_value` in double precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @param m unsigned 32-bit integer at which the character is evaluated
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_character_value`
     */
    fun dirichletCharacterValue(q: Long, n: Long, m: Long): DoubleArray =
        JavaSpecial.dirichletCharacterValue(q, n, m)

    /**
     * Calculate `dirichlet_l` in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_l_f32`
     */
    fun dirichletL(re: Float, im: Float, q: Long, n: Long): FloatArray =
        JavaSpecial.dirichletL(re, im, q, n)

    /**
     * Calculate `dirichlet_character_value` in float precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @param m unsigned 32-bit integer at which the character is evaluated
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     *
     * C functions: `rm_special_dirichlet_character_value_f32`
     */
    fun dirichletCharacterValueFloat(q: Long, n: Long, m: Long): FloatArray =
        JavaSpecial.dirichletCharacterValueFloat(q, n, m)

    /**
     * Calculate `dirichlet_character_info` in integer precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return four values: 1 if principal, 1 if even, the order, the conductor
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    fun dirichletCharacterInfo(q: Long, n: Long): LongArray =
        JavaSpecial.dirichletCharacterInfo(q, n)

    /**
     * Calculate a whole column with one call into the C library. Each row uses the plain function
     * of the same name. A column of length 1 is used for every row. A bad row has NaN in the value
     * and a status that is not 0.
     * @param name the C name of the function, for example `"ln_gamma"`
     * @param columns one column for each input of the function
     * @return the value column and the status column
     * @throws SpecialException if the call itself is wrong: unknown name, wrong number of columns,
     * or columns of other lengths
     */
    fun callArray(name: String, vararg columns: DoubleArray): BulkResult =
        JavaSpecial.callArray(name, *columns)

    /**
     * The second bulk call: `callArray` with statistics. The C library calls the function for
     * every row and counts the results into `stats`, in one call. `callArray` does not change.
     * @param name the C name of the function, for example `"erf"`
     * @param stats the statistics to count into; pass the same object to continue over chunks
     * @param firstRow the number of the first row of this call in the whole file
     * @param values false leaves the value column empty when only the statistics are wanted
     * @param columns one column for each input of the function
     * @return the value column and the status column
     * @throws SpecialException if the call itself is wrong
     */
    fun callArrayStats(name: String, stats: BulkStatistics, firstRow: Long = 0L, values: Boolean = true, vararg columns: DoubleArray): BulkResult =
        JavaSpecial.callArrayStats(name, stats, firstRow, values, *columns)

    /**
     * Calculates `besselINu` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_i_nu_u`
     */
    fun besselINu(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselINu(nu, x)

    /**
     * Calculates `besselINuScaled` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_i_nu_scaled_u`
     */
    fun besselINuScaled(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselINuScaled(nu, x)

    /**
     * Calculates `besselJNu` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_j_nu_u`
     */
    fun besselJNu(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselJNu(nu, x)

    /**
     * Calculates `besselKNu` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_k_nu_u`
     */
    fun besselKNu(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselKNu(nu, x)

    /**
     * Calculates `besselKNuScaled` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_k_nu_scaled_u`
     */
    fun besselKNuScaled(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselKNuScaled(nu, x)

    /**
     * Calculates `besselYNu` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bessel_y_nu_u`
     */
    fun besselYNu(nu: Measured, x: Measured): MeasuredResult =
        JavaSpecial.besselYNu(nu, x)

    /**
     * Calculates `boseEinstein` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_bose_einstein_u`
     */
    fun boseEinstein(s: Measured, x: Measured): MeasuredResult =
        JavaSpecial.boseEinstein(s, x)

    /**
     * Calculates `cosIntegral` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_cos_integral_u`
     */
    fun cosIntegral(x: Measured): MeasuredResult =
        JavaSpecial.cosIntegral(x)

    /**
     * Calculates `coshIntegral` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_cosh_integral_u`
     */
    fun coshIntegral(x: Measured): MeasuredResult =
        JavaSpecial.coshIntegral(x)

    /**
     * Calculates `expintEi` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expint_ei_u`
     */
    fun expintEi(x: Measured): MeasuredResult =
        JavaSpecial.expintEi(x)

    /**
     * Calculates `expintEiScaled` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expint_ei_scaled_u`
     */
    fun expintEiScaled(x: Measured): MeasuredResult =
        JavaSpecial.expintEiScaled(x)

    /**
     * Calculates `expintEin` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expint_ein_u`
     */
    fun expintEin(x: Measured): MeasuredResult =
        JavaSpecial.expintEin(x)

    /**
     * Calculates `expit` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_expit_u`
     */
    fun expit(x: Measured): MeasuredResult =
        JavaSpecial.expit(x)

    /**
     * Calculates `exprel` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_exprel_u`
     */
    fun exprel(x: Measured): MeasuredResult =
        JavaSpecial.exprel(x)

    /**
     * Calculates `fermiDirac` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_fermi_dirac_u`
     */
    fun fermiDirac(s: Measured, x: Measured): MeasuredResult =
        JavaSpecial.fermiDirac(s, x)

    /**
     * Calculates `fresnelC` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_fresnel_c_u`
     */
    fun fresnelC(x: Measured): MeasuredResult =
        JavaSpecial.fresnelC(x)

    /**
     * Calculates `fresnelS` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_fresnel_s_u`
     */
    fun fresnelS(x: Measured): MeasuredResult =
        JavaSpecial.fresnelS(x)

    /**
     * Calculates `hyp1f1` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_hyp1f1_u`
     */
    fun hyp1f1(a: Measured, b: Measured, x: Measured): MeasuredResult =
        JavaSpecial.hyp1f1(a, b, x)

    /**
     * Calculates `hyperu` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_hyperu_u`
     */
    fun hyperu(a: Measured, b: Measured, x: Measured): MeasuredResult =
        JavaSpecial.hyperu(a, b, x)

    /**
     * Calculates `lambertW0` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_lambert_w0_u`
     */
    fun lambertW0(x: Measured): MeasuredResult =
        JavaSpecial.lambertW0(x)

    /**
     * Calculates `lambertWm1` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_lambert_wm1_u`
     */
    fun lambertWm1(x: Measured): MeasuredResult =
        JavaSpecial.lambertWm1(x)

    /**
     * Calculates `log1pexp` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_log1pexp_u`
     */
    fun log1pexp(x: Measured): MeasuredResult =
        JavaSpecial.log1pexp(x)

    /**
     * Calculates `logIntegral` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_log_integral_u`
     */
    fun logIntegral(x: Measured): MeasuredResult =
        JavaSpecial.logIntegral(x)

    /**
     * Calculates `logIntegralOffset` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_log_integral_offset_u`
     */
    fun logIntegralOffset(x: Measured): MeasuredResult =
        JavaSpecial.logIntegralOffset(x)

    /**
     * Calculates `logit` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_logit_u`
     */
    fun logit(p: Measured): MeasuredResult =
        JavaSpecial.logit(p)

    /**
     * Calculates `polylog` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_polylog_u`
     */
    fun polylog(s: Measured, x: Measured): MeasuredResult =
        JavaSpecial.polylog(s, x)

    /**
     * Calculates `sinIntegral` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_sin_integral_u`
     */
    fun sinIntegral(x: Measured): MeasuredResult =
        JavaSpecial.sinIntegral(x)

    /**
     * Calculates `sinc` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_sinc_u`
     */
    fun sinc(x: Measured): MeasuredResult =
        JavaSpecial.sinc(x)

    /**
     * Calculates `sinhIntegral` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_sinh_integral_u`
     */
    fun sinhIntegral(x: Measured): MeasuredResult =
        JavaSpecial.sinhIntegral(x)

    /**
     * Calculates `voigtProfile` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param sigma the measured argument
     * @param gamma the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_voigt_profile_u`
     */
    fun voigtProfile(x: Measured, sigma: Measured, gamma: Measured): MeasuredResult =
        JavaSpecial.voigtProfile(x, sigma, gamma)

    /**
     * Calculates `wrightOmega` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_wright_omega_u`
     */
    fun wrightOmega(x: Measured): MeasuredResult =
        JavaSpecial.wrightOmega(x)

    /**
     * Calculates `xlogy` with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param y the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     *
     * C functions: `rm_special_xlogy_u`
     */
    fun xlogy(x: Measured, y: Measured): MeasuredResult =
        JavaSpecial.xlogy(x, y)

    /**
     * Make empty statistics for a bulk call with the parts that are asked for.
     * The Java class `BulkStatistics` does the work; close the result when it is done.
     *
     * C functions: `rm_special_bulk_stats_merge`, `rm_special_call_batch`, `rm_special_call_batch_stats`, `rm_special_dirichlet_character_info`, `rm_special_error_kind`, `rm_special_function_arity`, `rm_special_function_count`, `rm_special_function_id`, `rm_special_function_name`, `rm_special_note_text`, `rm_special_summary_init`, `rm_special_summary_values_get`
     *
     * @param withSummary whether the summary of all rows is wanted
     * @param limits up to 16 limits, each counted as below and at or above
     * @param bins the number of histogram bins (1 to 256), or 0 for no histogram
     * @param low the low edge of the histogram
     * @param high the high edge of the histogram
     * @param groupIds one group number for each row of the whole file, or null
     * @return the empty statistics
     * @throws SpecialException if a part is wrong
     */
    fun bulkStatistics(
        withSummary: Boolean = true,
        limits: DoubleArray = DoubleArray(0),
        bins: Int = 0,
        low: Double = 0.0,
        high: Double = 0.0,
        groupIds: LongArray? = null,
    ): BulkStatistics = BulkStatistics(withSummary, limits, bins, low, high, groupIds)
}
