package com.ricemath.special;

/** Real special functions backed by the C library. Arguments and results are
 * dimensionless. Every call owns and closes its native output storage.
 * See the Java user page for domains, definitions and examples.
 */
public final class Special {
    private Special() {}

    /** The number of functions in the bulk catalogue.
     * @return the number of valid ids
     */
    public static int functionCount() { return Native.functionCount(); }

    /** The C name of a bulk function.
     * @param function an id from 0 through functionCount() - 1
     * @return the function name
     * @throws SpecialException if the id is outside the catalogue
     */
    public static String functionName(int function) { return Native.functionName(function); }


    /** Return the C library version.
     * @return version string
     */
    public static String version() { return Native.string("rm_special_version"); }

    /** Decode an existing C error code.
     * @param code C error code
     * @return error kind, or OK for success
     */
    public static SpecialException.Kind errorKind(int code) {
        return SpecialException.Kind.fromCode(Native.kind(code));
    }

    /** Give the C name of an error kind.
     * @param code C error code
     * @return static C kind name, copied into a Java string
     */
    public static String errorKindName(int code) {
        return Native.string("rm_special_error_kind_name", code);
    }

    /** Calculate {@code gamma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gamma(double x) {
        return Native.call("rm_special_gamma", false, x).doubleValue();
    }

    /** Calculate {@code gamma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gamma(float x) {
        return Native.call("rm_special_gamma_f32", true, x).floatValue();
    }

    /** Calculate {@code ln_gamma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnGamma(double x) {
        return Native.call("rm_special_ln_gamma", false, x).doubleValue();
    }

    /** Calculate {@code ln_gamma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnGamma(float x) {
        return Native.call("rm_special_ln_gamma_f32", true, x).floatValue();
    }

    /** Calculate {@code gamma_sign} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaSign(double x) {
        return Native.call("rm_special_gamma_sign", false, x).doubleValue();
    }

    /** Calculate {@code gamma_sign} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaSign(float x) {
        return Native.call("rm_special_gamma_sign_f32", true, x).floatValue();
    }

    /** Calculate {@code digamma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double digamma(double x) {
        return Native.call("rm_special_digamma", false, x).doubleValue();
    }

    /** Calculate {@code digamma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float digamma(float x) {
        return Native.call("rm_special_digamma_f32", true, x).floatValue();
    }

    /** Calculate {@code trigamma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double trigamma(double x) {
        return Native.call("rm_special_trigamma", false, x).doubleValue();
    }

    /** Calculate {@code trigamma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float trigamma(float x) {
        return Native.call("rm_special_trigamma_f32", true, x).floatValue();
    }

    /** Calculate {@code erf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erf(double x) {
        return Native.call("rm_special_erf", false, x).doubleValue();
    }

    /** Calculate {@code erf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erf(float x) {
        return Native.call("rm_special_erf_f32", true, x).floatValue();
    }

    /** Calculate {@code erfc} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erfc(double x) {
        return Native.call("rm_special_erfc", false, x).doubleValue();
    }

    /** Calculate {@code erfc} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erfc(float x) {
        return Native.call("rm_special_erfc_f32", true, x).floatValue();
    }

    /** Calculate {@code erfcx} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erfcx(double x) {
        return Native.call("rm_special_erfcx", false, x).doubleValue();
    }

    /** Calculate {@code erfcx} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erfcx(float x) {
        return Native.call("rm_special_erfcx_f32", true, x).floatValue();
    }

    /** Calculate {@code dawson} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double dawson(double x) {
        return Native.call("rm_special_dawson", false, x).doubleValue();
    }

    /** Calculate {@code dawson} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float dawson(float x) {
        return Native.call("rm_special_dawson_f32", true, x).floatValue();
    }

    /** Calculate {@code erf_inv} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erfInv(double p) {
        return Native.call("rm_special_erf_inv", false, p).doubleValue();
    }

    /** Calculate {@code erf_inv} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erfInv(float p) {
        return Native.call("rm_special_erf_inv_f32", true, p).floatValue();
    }

    /** Calculate {@code erfc_inv} in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erfcInv(double q) {
        return Native.call("rm_special_erfc_inv", false, q).doubleValue();
    }

    /** Calculate {@code erfc_inv} in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erfcInv(float q) {
        return Native.call("rm_special_erfc_inv_f32", true, q).floatValue();
    }

    /** Calculate {@code beta} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double beta(double a, double b) {
        return Native.call("rm_special_beta", false, a, b).doubleValue();
    }

    /** Calculate {@code beta} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float beta(float a, float b) {
        return Native.call("rm_special_beta_f32", true, a, b).floatValue();
    }

    /** Calculate {@code ln_beta} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnBeta(double a, double b) {
        return Native.call("rm_special_ln_beta", false, a, b).doubleValue();
    }

    /** Calculate {@code ln_beta} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnBeta(float a, float b) {
        return Native.call("rm_special_ln_beta_f32", true, a, b).floatValue();
    }

    /** Calculate {@code gamma_ratio} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaRatio(double a, double b) {
        return Native.call("rm_special_gamma_ratio", false, a, b).doubleValue();
    }

    /** Calculate {@code gamma_ratio} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaRatio(float a, float b) {
        return Native.call("rm_special_gamma_ratio_f32", true, a, b).floatValue();
    }

    /** Calculate {@code pochhammer} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double pochhammer(double x, double n) {
        return Native.call("rm_special_pochhammer", false, x, n).doubleValue();
    }

    /** Calculate {@code pochhammer} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float pochhammer(float x, float n) {
        return Native.call("rm_special_pochhammer_f32", true, x, n).floatValue();
    }

    /** Calculate {@code gamma_p} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaP(double a, double x) {
        return Native.call("rm_special_gamma_p", false, a, x).doubleValue();
    }

    /** Calculate {@code gamma_p} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaP(float a, float x) {
        return Native.call("rm_special_gamma_p_f32", true, a, x).floatValue();
    }

    /** Calculate {@code gamma_q} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaQ(double a, double x) {
        return Native.call("rm_special_gamma_q", false, a, x).doubleValue();
    }

    /** Calculate {@code gamma_q} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaQ(float a, float x) {
        return Native.call("rm_special_gamma_q_f32", true, a, x).floatValue();
    }

    /** Calculate {@code gamma_p_inv} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaPInv(double a, double p) {
        return Native.call("rm_special_gamma_p_inv", false, a, p).doubleValue();
    }

    /** Calculate {@code gamma_p_inv} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaPInv(float a, float p) {
        return Native.call("rm_special_gamma_p_inv_f32", true, a, p).floatValue();
    }

    /** Calculate {@code gamma_q_inv} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaQInv(double a, double q) {
        return Native.call("rm_special_gamma_q_inv", false, a, q).doubleValue();
    }

    /** Calculate {@code gamma_q_inv} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaQInv(float a, float q) {
        return Native.call("rm_special_gamma_q_inv_f32", true, a, q).floatValue();
    }

    /** Calculate {@code beta_inc} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double betaInc(double a, double b, double x) {
        return Native.call("rm_special_beta_inc", false, a, b, x).doubleValue();
    }

    /** Calculate {@code beta_inc} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float betaInc(float a, float b, float x) {
        return Native.call("rm_special_beta_inc_f32", true, a, b, x).floatValue();
    }

    /** Calculate {@code beta_inc_inv} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double betaIncInv(double a, double b, double p) {
        return Native.call("rm_special_beta_inc_inv", false, a, b, p).doubleValue();
    }

    /** Calculate {@code beta_inc_inv} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float betaIncInv(float a, float b, float p) {
        return Native.call("rm_special_beta_inc_inv_f32", true, a, b, p).floatValue();
    }

    /** Calculate {@code chi2_cdf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double chi2Cdf(double x, double k) {
        return Native.call("rm_special_chi2_cdf", false, x, k).doubleValue();
    }

    /** Calculate {@code chi2_cdf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float chi2Cdf(float x, float k) {
        return Native.call("rm_special_chi2_cdf_f32", true, x, k).floatValue();
    }

    /** Calculate {@code chi2_sf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double chi2Sf(double x, double k) {
        return Native.call("rm_special_chi2_sf", false, x, k).doubleValue();
    }

    /** Calculate {@code chi2_sf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float chi2Sf(float x, float k) {
        return Native.call("rm_special_chi2_sf_f32", true, x, k).floatValue();
    }

    /** Calculate {@code chi_square_quantile} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double chiSquareQuantile(double p, double k) {
        return Native.call("rm_special_chi_square_quantile", false, p, k).doubleValue();
    }

    /** Calculate {@code chi_square_quantile} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float chiSquareQuantile(float p, float k) {
        return Native.call("rm_special_chi_square_quantile_f32", true, p, k).floatValue();
    }

    /** Calculate {@code chi_square_quantile_upper} in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double chiSquareQuantileUpper(double q, double k) {
        return Native.call("rm_special_chi_square_quantile_upper", false, q, k).doubleValue();
    }

    /** Calculate {@code chi_square_quantile_upper} in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float chiSquareQuantileUpper(float q, float k) {
        return Native.call("rm_special_chi_square_quantile_upper_f32", true, q, k).floatValue();
    }

    /** Calculate {@code poisson_cdf} in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double poissonCdf(double k, double mean) {
        return Native.call("rm_special_poisson_cdf", false, k, mean).doubleValue();
    }

    /** Calculate {@code poisson_cdf} in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float poissonCdf(float k, float mean) {
        return Native.call("rm_special_poisson_cdf_f32", true, k, mean).floatValue();
    }

    /** Calculate {@code poisson_sf} in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double poissonSf(double k, double mean) {
        return Native.call("rm_special_poisson_sf", false, k, mean).doubleValue();
    }

    /** Calculate {@code poisson_sf} in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param mean finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float poissonSf(float k, float mean) {
        return Native.call("rm_special_poisson_sf_f32", true, k, mean).floatValue();
    }

    /** Calculate {@code student_t_sf} in double precision.
     * @param t finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double studentTSf(double t, double df) {
        return Native.call("rm_special_student_t_sf", false, t, df).doubleValue();
    }

    /** Calculate {@code student_t_sf} in float precision.
     * @param t finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float studentTSf(float t, float df) {
        return Native.call("rm_special_student_t_sf_f32", true, t, df).floatValue();
    }

    /** Calculate {@code student_t_ppf} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double studentTPpf(double p, double df) {
        return Native.call("rm_special_student_t_ppf", false, p, df).doubleValue();
    }

    /** Calculate {@code student_t_ppf} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float studentTPpf(float p, float df) {
        return Native.call("rm_special_student_t_ppf_f32", true, p, df).floatValue();
    }

    /** Calculate {@code student_t_two_sided_quantile} in double precision.
     * @param confidence finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double studentTTwoSidedQuantile(double confidence, double df) {
        return Native.call("rm_special_student_t_two_sided_quantile", false, confidence, df).doubleValue();
    }

    /** Calculate {@code student_t_two_sided_quantile} in float precision.
     * @param confidence finite, dimensionless argument; see the user page for its domain
     * @param df finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float studentTTwoSidedQuantile(float confidence, float df) {
        return Native.call("rm_special_student_t_two_sided_quantile_f32", true, confidence, df).floatValue();
    }

    /** Calculate {@code gamma_dist_cdf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaDistCdf(double x, double shape, double scale) {
        return Native.call("rm_special_gamma_dist_cdf", false, x, shape, scale).doubleValue();
    }

    /** Calculate {@code gamma_dist_cdf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaDistCdf(float x, float shape, float scale) {
        return Native.call("rm_special_gamma_dist_cdf_f32", true, x, shape, scale).floatValue();
    }

    /** Calculate {@code gamma_dist_sf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaDistSf(double x, double shape, double scale) {
        return Native.call("rm_special_gamma_dist_sf", false, x, shape, scale).doubleValue();
    }

    /** Calculate {@code gamma_dist_sf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaDistSf(float x, float shape, float scale) {
        return Native.call("rm_special_gamma_dist_sf_f32", true, x, shape, scale).floatValue();
    }

    /** Calculate {@code gamma_dist_quantile} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gammaDistQuantile(double p, double shape, double scale) {
        return Native.call("rm_special_gamma_dist_quantile", false, p, shape, scale).doubleValue();
    }

    /** Calculate {@code gamma_dist_quantile} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param shape finite, dimensionless argument; see the user page for its domain
     * @param scale finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gammaDistQuantile(float p, float shape, float scale) {
        return Native.call("rm_special_gamma_dist_quantile_f32", true, p, shape, scale).floatValue();
    }

    /** Calculate {@code f_quantile} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fQuantile(double p, double d1, double d2) {
        return Native.call("rm_special_f_quantile", false, p, d1, d2).doubleValue();
    }

    /** Calculate {@code f_quantile} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fQuantile(float p, float d1, float d2) {
        return Native.call("rm_special_f_quantile_f32", true, p, d1, d2).floatValue();
    }

    /** Calculate {@code f_quantile_upper} in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fQuantileUpper(double q, double d1, double d2) {
        return Native.call("rm_special_f_quantile_upper", false, q, d1, d2).doubleValue();
    }

    /** Calculate {@code f_quantile_upper} in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fQuantileUpper(float q, float d1, float d2) {
        return Native.call("rm_special_f_quantile_upper_f32", true, q, d1, d2).floatValue();
    }

    /** Calculate {@code binomial_sf} in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double binomialSf(double k, double n, double p) {
        return Native.call("rm_special_binomial_sf", false, k, n, p).doubleValue();
    }

    /** Calculate {@code binomial_sf} in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float binomialSf(float k, float n, float p) {
        return Native.call("rm_special_binomial_sf_f32", true, k, n, p).floatValue();
    }

    /** Calculate {@code neg_binomial_cdf} in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param r finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double negBinomialCdf(double k, double r, double p) {
        return Native.call("rm_special_neg_binomial_cdf", false, k, r, p).doubleValue();
    }

    /** Calculate {@code neg_binomial_cdf} in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param r finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float negBinomialCdf(float k, float r, float p) {
        return Native.call("rm_special_neg_binomial_cdf_f32", true, k, r, p).floatValue();
    }

    /** Calculate {@code erfi} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double erfi(double x) {
        return Native.call("rm_special_erfi", false, x).doubleValue();
    }

    /** Calculate {@code erfi} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float erfi(float x) {
        return Native.call("rm_special_erfi_f32", true, x).floatValue();
    }

    /** Calculate {@code ln_erfc} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnErfc(double x) {
        return Native.call("rm_special_ln_erfc", false, x).doubleValue();
    }

    /** Calculate {@code ln_erfc} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnErfc(float x) {
        return Native.call("rm_special_ln_erfc_f32", true, x).floatValue();
    }

    /** Calculate {@code normal_cdf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double normalCdf(double x) {
        return Native.call("rm_special_normal_cdf", false, x).doubleValue();
    }

    /** Calculate {@code normal_cdf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float normalCdf(float x) {
        return Native.call("rm_special_normal_cdf_f32", true, x).floatValue();
    }

    /** Calculate {@code ln_normal_cdf} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnNormalCdf(double x) {
        return Native.call("rm_special_ln_normal_cdf", false, x).doubleValue();
    }

    /** Calculate {@code ln_normal_cdf} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnNormalCdf(float x) {
        return Native.call("rm_special_ln_normal_cdf_f32", true, x).floatValue();
    }

    /** Calculate {@code normal_quantile} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double normalQuantile(double p) {
        return Native.call("rm_special_normal_quantile", false, p).doubleValue();
    }

    /** Calculate {@code normal_quantile} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float normalQuantile(float p) {
        return Native.call("rm_special_normal_quantile_f32", true, p).floatValue();
    }

    /** Calculate {@code normal_quantile_upper} in double precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double normalQuantileUpper(double q) {
        return Native.call("rm_special_normal_quantile_upper", false, q).doubleValue();
    }

    /** Calculate {@code normal_quantile_upper} in float precision.
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float normalQuantileUpper(float q) {
        return Native.call("rm_special_normal_quantile_upper_f32", true, q).floatValue();
    }

    /** Calculate {@code ln_normal_quantile} in double precision.
     * @param ln_p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnNormalQuantile(double ln_p) {
        return Native.call("rm_special_ln_normal_quantile", false, ln_p).doubleValue();
    }

    /** Calculate {@code ln_normal_quantile} in float precision.
     * @param ln_p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnNormalQuantile(float ln_p) {
        return Native.call("rm_special_ln_normal_quantile_f32", true, ln_p).floatValue();
    }

    /** Calculate {@code binomial} in double precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double binomial(double n, double k) {
        return Native.call("rm_special_binomial", false, n, k).doubleValue();
    }

    /** Calculate {@code binomial} in float precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float binomial(float n, float k) {
        return Native.call("rm_special_binomial_f32", true, n, k).floatValue();
    }

    /** Calculate {@code ln_binomial} in double precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnBinomial(double n, double k) {
        return Native.call("rm_special_ln_binomial", false, n, k).doubleValue();
    }

    /** Calculate {@code ln_binomial} in float precision.
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param k finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnBinomial(float n, float k) {
        return Native.call("rm_special_ln_binomial_f32", true, n, k).floatValue();
    }

    /** Calculate {@code ln_pochhammer} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lnPochhammer(double x, double n) {
        return Native.call("rm_special_ln_pochhammer", false, x, n).doubleValue();
    }

    /** Calculate {@code ln_pochhammer} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lnPochhammer(float x, float n) {
        return Native.call("rm_special_ln_pochhammer_f32", true, x, n).floatValue();
    }

    /** Calculate {@code beta_inc_c} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double betaIncC(double a, double b, double x) {
        return Native.call("rm_special_beta_inc_c", false, a, b, x).doubleValue();
    }

    /** Calculate {@code beta_inc_c} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float betaIncC(float a, float b, float x) {
        return Native.call("rm_special_beta_inc_c_f32", true, a, b, x).floatValue();
    }

    /** Calculate {@code student_t_cdf} in double precision.
     * @param df finite, dimensionless argument; see the user page for its domain
     * @param t finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double studentTCdf(double df, double t) {
        return Native.call("rm_special_student_t_cdf", false, df, t).doubleValue();
    }

    /** Calculate {@code student_t_cdf} in float precision.
     * @param df finite, dimensionless argument; see the user page for its domain
     * @param t finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float studentTCdf(float df, float t) {
        return Native.call("rm_special_student_t_cdf_f32", true, df, t).floatValue();
    }

    /** Calculate {@code f_cdf} in double precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fCdf(double d1, double d2, double x) {
        return Native.call("rm_special_f_cdf", false, d1, d2, x).doubleValue();
    }

    /** Calculate {@code f_cdf} in float precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fCdf(float d1, float d2, float x) {
        return Native.call("rm_special_f_cdf_f32", true, d1, d2, x).floatValue();
    }

    /** Calculate {@code f_sf} in double precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fSf(double d1, double d2, double x) {
        return Native.call("rm_special_f_sf", false, d1, d2, x).doubleValue();
    }

    /** Calculate {@code f_sf} in float precision.
     * @param d1 finite, dimensionless argument; see the user page for its domain
     * @param d2 finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fSf(float d1, float d2, float x) {
        return Native.call("rm_special_f_sf_f32", true, d1, d2, x).floatValue();
    }

    /** Calculate {@code binomial_cdf} in double precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double binomialCdf(double k, double n, double p) {
        return Native.call("rm_special_binomial_cdf", false, k, n, p).doubleValue();
    }

    /** Calculate {@code binomial_cdf} in float precision.
     * @param k finite, dimensionless argument; see the user page for its domain
     * @param n finite, dimensionless argument; see the user page for its domain
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float binomialCdf(float k, float n, float p) {
        return Native.call("rm_special_binomial_cdf_f32", true, k, n, p).floatValue();
    }

    /** Calculate {@code expint_en} in double precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double expintEn(long n, double x) {
        return Native.call("rm_special_expint_en", false, Native.unsigned(n), x).doubleValue();
    }

    /** Calculate {@code expint_en} in float precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float expintEn(long n, float x) {
        return Native.call("rm_special_expint_en_f32", true, Native.unsigned(n), x).floatValue();
    }

    /** Calculate {@code expint_e1} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double expintE1(double x) {
        return Native.call("rm_special_expint_e1", false, x).doubleValue();
    }

    /** Calculate {@code expint_e1} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float expintE1(float x) {
        return Native.call("rm_special_expint_e1_f32", true, x).floatValue();
    }

    /** Calculate {@code polygamma} in double precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double polygamma(long n, double x) {
        return Native.call("rm_special_polygamma", false, Native.unsigned(n), x).doubleValue();
    }

    /** Calculate {@code polygamma} in float precision.
     * @param n unsigned 32-bit order, from 0 through 4294967295
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float polygamma(long n, float x) {
        return Native.call("rm_special_polygamma_f32", true, Native.unsigned(n), x).floatValue();
    }

    /** Calculate {@code hurwitz_zeta} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hurwitzZeta(double s, double q) {
        return Native.call("rm_special_hurwitz_zeta", false, s, q).doubleValue();
    }

    /** Calculate {@code hurwitz_zeta} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param q finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hurwitzZeta(float s, float q) {
        return Native.call("rm_special_hurwitz_zeta_f32", true, s, q).floatValue();
    }

    /** Calculate {@code zeta} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double zeta(double s) {
        return Native.call("rm_special_zeta", false, s).doubleValue();
    }

    /** Calculate {@code zeta} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float zeta(float s) {
        return Native.call("rm_special_zeta_f32", true, s).floatValue();
    }

    /** Calculate {@code zetac} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double zetac(double s) {
        return Native.call("rm_special_zetac", false, s).doubleValue();
    }

    /** Calculate {@code zetac} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float zetac(float s) {
        return Native.call("rm_special_zetac_f32", true, s).floatValue();
    }

    /** Calculate {@code dilog} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double dilog(double x) {
        return Native.call("rm_special_dilog", false, x).doubleValue();
    }

    /** Calculate {@code dilog} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float dilog(float x) {
        return Native.call("rm_special_dilog_f32", true, x).floatValue();
    }

    /** Calculate {@code dirichlet_eta} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double dirichletEta(double s) {
        return Native.call("rm_special_dirichlet_eta", false, s).doubleValue();
    }

    /** Calculate {@code dirichlet_eta} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float dirichletEta(float s) {
        return Native.call("rm_special_dirichlet_eta_f32", true, s).floatValue();
    }

    /** Calculate {@code struve_h0} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double struveH0(double x) {
        return Native.call("rm_special_struve_h0", false, x).doubleValue();
    }

    /** Calculate {@code struve_h0} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float struveH0(float x) {
        return Native.call("rm_special_struve_h0_f32", true, x).floatValue();
    }

    /** Calculate {@code struve_h1} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double struveH1(double x) {
        return Native.call("rm_special_struve_h1", false, x).doubleValue();
    }

    /** Calculate {@code struve_h1} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float struveH1(float x) {
        return Native.call("rm_special_struve_h1_f32", true, x).floatValue();
    }

    /** Calculate {@code struve_l0} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double struveL0(double x) {
        return Native.call("rm_special_struve_l0", false, x).doubleValue();
    }

    /** Calculate {@code struve_l0} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float struveL0(float x) {
        return Native.call("rm_special_struve_l0_f32", true, x).floatValue();
    }

    /** Calculate {@code struve_l1} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double struveL1(double x) {
        return Native.call("rm_special_struve_l1", false, x).doubleValue();
    }

    /** Calculate {@code struve_l1} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float struveL1(float x) {
        return Native.call("rm_special_struve_l1_f32", true, x).floatValue();
    }

    /**
     * Propagates uncertainty through gamma, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through lnGamma, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult lnGammaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_ln_gamma_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through digamma, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult digammaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_digamma_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through trigamma, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult trigammaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_trigamma_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through erf, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult erfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_erf_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through erfc, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult erfcPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_erfc_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through erfcx, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult erfcxPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_erfcx_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through dawson, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult dawsonPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_dawson_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through erfInv, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult erfInvPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_erf_inv_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through erfcInv, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult erfcInvPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_erfc_inv_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through beta, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult betaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_beta_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through lnBeta, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult lnBetaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_ln_beta_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through gammaRatio, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_ratio_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through pochhammer, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult pochhammerPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_pochhammer_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through gammaP, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaPPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_p_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through gammaQ, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaQPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_q_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through gammaPInv, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaPInvPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_p_inv_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through gammaQInv, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult gammaQInvPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_gamma_q_inv_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through betaInc, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult betaIncPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_beta_inc_propagate", values, stdDevs, correlation);
    }

    /**
     * Propagates uncertainty through betaIncInv, with arrays as input.
     *
     * @param values the input values, in the order of the plain function
     * @param stdDevs the standard uncertainties, one for each input
     * @param correlation the n by n correlation matrix, or null for the identity
     * @return the result with value, stdDev, gradient and warnings
     * @throws SpecialException when an input is invalid
     */
    public static MeasuredResult betaIncInvPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("rm_special_beta_inc_inv_propagate", values, stdDevs, correlation);
    }

    // Uncertainty overloads: one for each in-scope method, all inputs Measured.

    /**
     * Calculates {@code gamma} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gamma(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_gamma_propagate", x);
    }

    /**
     * Calculates {@code lnGamma} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnGamma(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_ln_gamma_propagate", x);
    }

    /**
     * Calculates {@code digamma} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult digamma(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_digamma_propagate", x);
    }

    /**
     * Calculates {@code trigamma} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult trigamma(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_trigamma_propagate", x);
    }

    /**
     * Calculates {@code erf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erf(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_erf_propagate", x);
    }

    /**
     * Calculates {@code erfc} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erfc(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_erfc_propagate", x);
    }

    /**
     * Calculates {@code erfcx} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erfcx(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_erfcx_propagate", x);
    }

    /**
     * Calculates {@code dawson} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult dawson(Measured x) {
        return Native.propagateMeasured(new String[] {"x"}, "rm_special_dawson_propagate", x);
    }

    /**
     * Calculates {@code erfInv} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erfInv(Measured p) {
        return Native.propagateMeasured(new String[] {"p"}, "rm_special_erf_inv_propagate", p);
    }

    /**
     * Calculates {@code erfcInv} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erfcInv(Measured q) {
        return Native.propagateMeasured(new String[] {"q"}, "rm_special_erfc_inv_propagate", q);
    }

    /**
     * Calculates {@code beta} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult beta(Measured a, Measured b) {
        return Native.propagateMeasured(new String[] {"a", "b"}, "rm_special_beta_propagate", a, b);
    }

    /**
     * Calculates {@code lnBeta} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnBeta(Measured a, Measured b) {
        return Native.propagateMeasured(new String[] {"a", "b"}, "rm_special_ln_beta_propagate", a, b);
    }

    /**
     * Calculates {@code gammaRatio} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gammaRatio(Measured a, Measured b) {
        return Native.propagateMeasured(new String[] {"a", "b"}, "rm_special_gamma_ratio_propagate", a, b);
    }

    /**
     * Calculates {@code pochhammer} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param n the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult pochhammer(Measured x, Measured n) {
        return Native.propagateMeasured(new String[] {"x", "n"}, "rm_special_pochhammer_propagate", x, n);
    }

    /**
     * Calculates {@code gammaP} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gammaP(Measured a, Measured x) {
        return Native.propagateMeasured(new String[] {"a", "x"}, "rm_special_gamma_p_propagate", a, x);
    }

    /**
     * Calculates {@code gammaQ} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gammaQ(Measured a, Measured x) {
        return Native.propagateMeasured(new String[] {"a", "x"}, "rm_special_gamma_q_propagate", a, x);
    }

    /**
     * Calculates {@code gammaPInv} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gammaPInv(Measured a, Measured p) {
        return Native.propagateMeasured(new String[] {"a", "p"}, "rm_special_gamma_p_inv_propagate", a, p);
    }

    /**
     * Calculates {@code gammaQInv} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult gammaQInv(Measured a, Measured q) {
        return Native.propagateMeasured(new String[] {"a", "q"}, "rm_special_gamma_q_inv_propagate", a, q);
    }

    /**
     * Calculates {@code betaInc} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult betaInc(Measured a, Measured b, Measured x) {
        return Native.propagateMeasured(new String[] {"a", "b", "x"}, "rm_special_beta_inc_propagate", a, b, x);
    }

    /**
     * Calculates {@code betaIncInv} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult betaIncInv(Measured a, Measured b, Measured p) {
        return Native.propagateMeasured(new String[] {"a", "b", "p"}, "rm_special_beta_inc_inv_propagate", a, b, p);
    }

    /**
     * Calculates {@code erfi} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult erfi(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_erfi_u", null, x);
    }

    /**
     * Calculates {@code lnErfc} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnErfc(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_ln_erfc_u", null, x);
    }

    /**
     * Calculates {@code normalCdf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult normalCdf(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_normal_cdf_u", null, x);
    }

    /**
     * Calculates {@code lnNormalCdf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnNormalCdf(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_ln_normal_cdf_u", null, x);
    }

    /**
     * Calculates {@code normalQuantile} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult normalQuantile(Measured p) {
        return Native.measuredCall(new String[] {"p"}, "rm_special_normal_quantile_u", null, p);
    }

    /**
     * Calculates {@code normalQuantileUpper} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult normalQuantileUpper(Measured q) {
        return Native.measuredCall(new String[] {"q"}, "rm_special_normal_quantile_upper_u", null, q);
    }

    /**
     * Calculates {@code lnNormalQuantile} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param lnP the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnNormalQuantile(Measured lnP) {
        return Native.measuredCall(new String[] {"ln_p"}, "rm_special_ln_normal_quantile_u", null, lnP);
    }

    /**
     * Calculates {@code binomial} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n the measured argument
     * @param k the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult binomial(Measured n, Measured k) {
        return Native.measuredCall(new String[] {"n", "k"}, "rm_special_binomial_u", null, n, k);
    }

    /**
     * Calculates {@code lnBinomial} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n the measured argument
     * @param k the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnBinomial(Measured n, Measured k) {
        return Native.measuredCall(new String[] {"n", "k"}, "rm_special_ln_binomial_u", null, n, k);
    }

    /**
     * Calculates {@code lnPochhammer} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param n the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lnPochhammer(Measured x, Measured n) {
        return Native.measuredCall(new String[] {"x", "n"}, "rm_special_ln_pochhammer_u", null, x, n);
    }

    /**
     * Calculates {@code betaIncC} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult betaIncC(Measured a, Measured b, Measured x) {
        return Native.measuredCall(new String[] {"a", "b", "x"}, "rm_special_beta_inc_c_u", null, a, b, x);
    }

    /**
     * Calculates {@code studentTCdf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param df the measured argument
     * @param t the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult studentTCdf(Measured df, Measured t) {
        return Native.measuredCall(new String[] {"df", "t"}, "rm_special_student_t_cdf_u", null, df, t);
    }

    /**
     * Calculates {@code fCdf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param d1 the measured argument
     * @param d2 the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult fCdf(Measured d1, Measured d2, Measured x) {
        return Native.measuredCall(new String[] {"d1", "d2", "x"}, "rm_special_f_cdf_u", null, d1, d2, x);
    }

    /**
     * Calculates {@code fSf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param d1 the measured argument
     * @param d2 the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult fSf(Measured d1, Measured d2, Measured x) {
        return Native.measuredCall(new String[] {"d1", "d2", "x"}, "rm_special_f_sf_u", null, d1, d2, x);
    }

    /**
     * Calculates {@code binomialCdf} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param k the measured argument
     * @param n the measured argument
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult binomialCdf(Measured k, Measured n, Measured p) {
        return Native.measuredCall(new String[] {"k", "n", "p"}, "rm_special_binomial_cdf_u", null, k, n, p);
    }

    /**
     * Calculates {@code expintEn} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n unsigned 32-bit order, exact
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expintEn(long n, Measured x) {
        return Native.measuredCall(new String[] {"n", "x"}, "rm_special_expint_en_u", n, x);
    }

    /**
     * Calculates {@code expintE1} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expintE1(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_expint_e1_u", null, x);
    }

    /**
     * Calculates {@code polygamma} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param n unsigned 32-bit order, exact
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult polygamma(long n, Measured x) {
        return Native.measuredCall(new String[] {"n", "x"}, "rm_special_polygamma_u", n, x);
    }

    /**
     * Calculates {@code hurwitzZeta} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param q the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult hurwitzZeta(Measured s, Measured q) {
        return Native.measuredCall(new String[] {"s", "q"}, "rm_special_hurwitz_zeta_u", null, s, q);
    }

    /**
     * Calculates {@code zeta} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult zeta(Measured s) {
        return Native.measuredCall(new String[] {"s"}, "rm_special_zeta_u", null, s);
    }

    /**
     * Calculates {@code zetac} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult zetac(Measured s) {
        return Native.measuredCall(new String[] {"s"}, "rm_special_zetac_u", null, s);
    }

    /**
     * Calculates {@code dilog} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult dilog(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_dilog_u", null, x);
    }

    /**
     * Calculates {@code dirichletEta} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult dirichletEta(Measured s) {
        return Native.measuredCall(new String[] {"s"}, "rm_special_dirichlet_eta_u", null, s);
    }

    /**
     * Calculates {@code struveH0} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult struveH0(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_struve_h0_u", null, x);
    }

    /**
     * Calculates {@code struveH1} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult struveH1(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_struve_h1_u", null, x);
    }

    /**
     * Calculates {@code struveL0} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult struveL0(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_struve_l0_u", null, x);
    }

    /**
     * Calculates {@code struveL1} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult struveL1(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_struve_l1_u", null, x);
    }

    /** Calculate {@code bessel_j0} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJ0(double x) {
        return Native.call("rm_special_bessel_j0", false, x).doubleValue();
    }

    /** Calculate {@code bessel_j0} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJ0(float x) {
        return Native.call("rm_special_bessel_j0_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_j1} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJ1(double x) {
        return Native.call("rm_special_bessel_j1", false, x).doubleValue();
    }

    /** Calculate {@code bessel_j1} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJ1(float x) {
        return Native.call("rm_special_bessel_j1_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_y0} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselY0(double x) {
        return Native.call("rm_special_bessel_y0", false, x).doubleValue();
    }

    /** Calculate {@code bessel_y0} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselY0(float x) {
        return Native.call("rm_special_bessel_y0_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_y1} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselY1(double x) {
        return Native.call("rm_special_bessel_y1", false, x).doubleValue();
    }

    /** Calculate {@code bessel_y1} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselY1(float x) {
        return Native.call("rm_special_bessel_y1_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_i0} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselI0(double x) {
        return Native.call("rm_special_bessel_i0", false, x).doubleValue();
    }

    /** Calculate {@code bessel_i0} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselI0(float x) {
        return Native.call("rm_special_bessel_i0_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_i1} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselI1(double x) {
        return Native.call("rm_special_bessel_i1", false, x).doubleValue();
    }

    /** Calculate {@code bessel_i1} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselI1(float x) {
        return Native.call("rm_special_bessel_i1_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_i0e} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselI0e(double x) {
        return Native.call("rm_special_bessel_i0e", false, x).doubleValue();
    }

    /** Calculate {@code bessel_i0e} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselI0e(float x) {
        return Native.call("rm_special_bessel_i0e_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_i1e} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselI1e(double x) {
        return Native.call("rm_special_bessel_i1e", false, x).doubleValue();
    }

    /** Calculate {@code bessel_i1e} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselI1e(float x) {
        return Native.call("rm_special_bessel_i1e_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_k0} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselK0(double x) {
        return Native.call("rm_special_bessel_k0", false, x).doubleValue();
    }

    /** Calculate {@code bessel_k0} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselK0(float x) {
        return Native.call("rm_special_bessel_k0_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_k1} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselK1(double x) {
        return Native.call("rm_special_bessel_k1", false, x).doubleValue();
    }

    /** Calculate {@code bessel_k1} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselK1(float x) {
        return Native.call("rm_special_bessel_k1_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_k0e} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselK0e(double x) {
        return Native.call("rm_special_bessel_k0e", false, x).doubleValue();
    }

    /** Calculate {@code bessel_k0e} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselK0e(float x) {
        return Native.call("rm_special_bessel_k0e_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_k1e} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselK1e(double x) {
        return Native.call("rm_special_bessel_k1e", false, x).doubleValue();
    }

    /** Calculate {@code bessel_k1e} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselK1e(float x) {
        return Native.call("rm_special_bessel_k1e_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_ai} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyAi(double x) {
        return Native.call("rm_special_airy_ai", false, x).doubleValue();
    }

    /** Calculate {@code airy_ai} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyAi(float x) {
        return Native.call("rm_special_airy_ai_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_aip} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyAip(double x) {
        return Native.call("rm_special_airy_aip", false, x).doubleValue();
    }

    /** Calculate {@code airy_aip} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyAip(float x) {
        return Native.call("rm_special_airy_aip_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_bi} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyBi(double x) {
        return Native.call("rm_special_airy_bi", false, x).doubleValue();
    }

    /** Calculate {@code airy_bi} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyBi(float x) {
        return Native.call("rm_special_airy_bi_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_bip} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyBip(double x) {
        return Native.call("rm_special_airy_bip", false, x).doubleValue();
    }

    /** Calculate {@code airy_bip} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyBip(float x) {
        return Native.call("rm_special_airy_bip_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_aie} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyAie(double x) {
        return Native.call("rm_special_airy_aie", false, x).doubleValue();
    }

    /** Calculate {@code airy_aie} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyAie(float x) {
        return Native.call("rm_special_airy_aie_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_aipe} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyAipe(double x) {
        return Native.call("rm_special_airy_aipe", false, x).doubleValue();
    }

    /** Calculate {@code airy_aipe} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyAipe(float x) {
        return Native.call("rm_special_airy_aipe_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_bie} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyBie(double x) {
        return Native.call("rm_special_airy_bie", false, x).doubleValue();
    }

    /** Calculate {@code airy_bie} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyBie(float x) {
        return Native.call("rm_special_airy_bie_f32", true, x).floatValue();
    }

    /** Calculate {@code airy_bipe} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double airyBipe(double x) {
        return Native.call("rm_special_airy_bipe", false, x).doubleValue();
    }

    /** Calculate {@code airy_bipe} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float airyBipe(float x) {
        return Native.call("rm_special_airy_bipe_f32", true, x).floatValue();
    }

    /** Calculate {@code bessel_jn} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJn(int n, double x) {
        return Native.call("rm_special_bessel_jn", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_jn} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJn(int n, float x) {
        return Native.call("rm_special_bessel_jn_f32", true, n, x).floatValue();
    }

    /** Calculate {@code bessel_yn} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselYn(int n, double x) {
        return Native.call("rm_special_bessel_yn", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_yn} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselYn(int n, float x) {
        return Native.call("rm_special_bessel_yn_f32", true, n, x).floatValue();
    }

    /** Calculate {@code bessel_in} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselIn(int n, double x) {
        return Native.call("rm_special_bessel_in", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_in} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselIn(int n, float x) {
        return Native.call("rm_special_bessel_in_f32", true, n, x).floatValue();
    }

    /** Calculate {@code bessel_ine} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselIne(int n, double x) {
        return Native.call("rm_special_bessel_ine", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_ine} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselIne(int n, float x) {
        return Native.call("rm_special_bessel_ine_f32", true, n, x).floatValue();
    }

    /** Calculate {@code bessel_kn} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselKn(int n, double x) {
        return Native.call("rm_special_bessel_kn", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_kn} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselKn(int n, float x) {
        return Native.call("rm_special_bessel_kn_f32", true, n, x).floatValue();
    }

    /** Calculate {@code bessel_kne} in double precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselKne(int n, double x) {
        return Native.call("rm_special_bessel_kne", false, n, x).doubleValue();
    }

    /** Calculate {@code bessel_kne} in float precision.
     * @param n order, an integer from -100000 to 100000
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselKne(int n, float x) {
        return Native.call("rm_special_bessel_kne_f32", true, n, x).floatValue();
    }

    /** Calculate {@code spherical_bessel_j} in double precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double sphericalBesselJ(long n, double x) {
        return Native.call("rm_special_spherical_bessel_j", false, Native.unsigned(n), x).doubleValue();
    }

    /** Calculate {@code spherical_bessel_j} in float precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float sphericalBesselJ(long n, float x) {
        return Native.call("rm_special_spherical_bessel_j_f32", true, Native.unsigned(n), x).floatValue();
    }

    /** Calculate {@code spherical_bessel_y} in double precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double sphericalBesselY(long n, double x) {
        return Native.call("rm_special_spherical_bessel_y", false, Native.unsigned(n), x).doubleValue();
    }

    /** Calculate {@code spherical_bessel_y} in float precision.
     * @param n order, from 0 to 4294967295
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float sphericalBesselY(long n, float x) {
        return Native.call("rm_special_spherical_bessel_y_f32", true, Native.unsigned(n), x).floatValue();
    }

    /** Calculate {@code bessel_j_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselJFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_j_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_j_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselJFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_j_fill_f32", true, true, count, x));
    }

    /** Calculate {@code bessel_y_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselYFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_y_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_y_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselYFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_y_fill_f32", true, true, count, x));
    }

    /** Calculate {@code bessel_i_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselIFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_i_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_i_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselIFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_i_fill_f32", true, true, count, x));
    }

    /** Calculate {@code bessel_ie_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselIeFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_ie_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_ie_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselIeFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_ie_fill_f32", true, true, count, x));
    }

    /** Calculate {@code bessel_k_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselKFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_k_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_k_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselKFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_k_fill_f32", true, true, count, x));
    }

    /** Calculate {@code bessel_ke_fill} in double precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselKeFill(double x, int count) {
        return ((double[]) Native.buffer("rm_special_bessel_ke_fill", false, true, count, x));
    }

    /** Calculate {@code bessel_ke_fill} in float precision.
     * @param x finite argument; see the user page for its domain
     * @param count number of values to write
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselKeFill(float x, int count) {
        return ((float[]) Native.buffer("rm_special_bessel_ke_fill_f32", true, true, count, x));
    }

    /** Calculate {@code airy} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airy(double x) {
        return ((double[]) Native.buffer("rm_special_airy", false, false, 4, x));
    }

    /** Calculate {@code airy} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airy(float x) {
        return ((float[]) Native.buffer("rm_special_airy_f32", true, false, 4, x));
    }

    /** Calculate {@code airy_scaled} in double precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airyScaled(double x) {
        return ((double[]) Native.buffer("rm_special_airy_scaled", false, false, 4, x));
    }

    /** Calculate {@code airy_scaled} in float precision.
     * @param x finite argument; see the user page for its domain
     * @return the values in order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airyScaled(float x) {
        return ((float[]) Native.buffer("rm_special_airy_scaled_f32", true, false, 4, x));
    }

    /** Calculate {@code airy_ai_zeros} in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airyAiZeros(double[] out) {
        double[] zeros = (double[]) Native.buffer("rm_special_airy_ai_zeros", false, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_ai_zeros} in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airyAiZeros(float[] out) {
        float[] zeros = (float[]) Native.buffer("rm_special_airy_ai_zeros_f32", true, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_aip_zeros} in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airyAipZeros(double[] out) {
        double[] zeros = (double[]) Native.buffer("rm_special_airy_aip_zeros", false, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_aip_zeros} in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airyAipZeros(float[] out) {
        float[] zeros = (float[]) Native.buffer("rm_special_airy_aip_zeros_f32", true, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_bi_zeros} in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airyBiZeros(double[] out) {
        double[] zeros = (double[]) Native.buffer("rm_special_airy_bi_zeros", false, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_bi_zeros} in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airyBiZeros(float[] out) {
        float[] zeros = (float[]) Native.buffer("rm_special_airy_bi_zeros_f32", true, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_bip_zeros} in double precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] airyBipZeros(double[] out) {
        double[] zeros = (double[]) Native.buffer("rm_special_airy_bip_zeros", false, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code airy_bip_zeros} in float precision.
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] airyBipZeros(float[] out) {
        float[] zeros = (float[]) Native.buffer("rm_special_airy_bip_zeros_f32", true, true, out.length);
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code hyp1f1} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hyp1f1(double a, double b, double x) {
        return Native.call("rm_special_hyp1f1", false, a, b, x).doubleValue();
    }

    /** Calculate {@code hyp1f1} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hyp1f1(float a, float b, float x) {
        return Native.call("rm_special_hyp1f1_f32", true, a, b, x).floatValue();
    }

    /** Calculate {@code hyp1f1_regularized} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hyp1f1Regularized(double a, double b, double x) {
        return Native.call("rm_special_hyp1f1_regularized", false, a, b, x).doubleValue();
    }

    /** Calculate {@code hyp1f1_regularized} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hyp1f1Regularized(float a, float b, float x) {
        return Native.call("rm_special_hyp1f1_regularized_f32", true, a, b, x).floatValue();
    }

    /** Calculate {@code hyperu} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hyperu(double a, double b, double x) {
        return Native.call("rm_special_hyperu", false, a, b, x).doubleValue();
    }

    /** Calculate {@code hyperu} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hyperu(float a, float b, float x) {
        return Native.call("rm_special_hyperu_f32", true, a, b, x).floatValue();
    }

    /** Calculate {@code hyp2f1} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hyp2f1(double a, double b, double c, double x) {
        return Native.call("rm_special_hyp2f1", false, a, b, c, x).doubleValue();
    }

    /** Calculate {@code hyp2f1} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hyp2f1(float a, float b, float c, float x) {
        return Native.call("rm_special_hyp2f1_f32", true, a, b, c, x).floatValue();
    }

    /** Calculate {@code hyp2f1_regularized} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hyp2f1Regularized(double a, double b, double c, double x) {
        return Native.call("rm_special_hyp2f1_regularized", false, a, b, c, x).doubleValue();
    }

    /** Calculate {@code hyp2f1_regularized} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param c finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hyp2f1Regularized(float a, float b, float c, float x) {
        return Native.call("rm_special_hyp2f1_regularized_f32", true, a, b, c, x).floatValue();
    }

    /** Calculate {@code polylog} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double polylog(double s, double x) {
        return Native.call("rm_special_polylog", false, s, x).doubleValue();
    }

    /** Calculate {@code polylog} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float polylog(float s, float x) {
        return Native.call("rm_special_polylog_f32", true, s, x).floatValue();
    }

    /** Calculate {@code fermi_dirac} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fermiDirac(double s, double x) {
        return Native.call("rm_special_fermi_dirac", false, s, x).doubleValue();
    }

    /** Calculate {@code fermi_dirac} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fermiDirac(float s, float x) {
        return Native.call("rm_special_fermi_dirac_f32", true, s, x).floatValue();
    }

    /** Calculate {@code fermi_dirac_minus_half} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fermiDiracMinusHalf(double x) {
        return Native.call("rm_special_fermi_dirac_minus_half", false, x).doubleValue();
    }

    /** Calculate {@code fermi_dirac_minus_half} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fermiDiracMinusHalf(float x) {
        return Native.call("rm_special_fermi_dirac_minus_half_f32", true, x).floatValue();
    }

    /** Calculate {@code fermi_dirac_half} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fermiDiracHalf(double x) {
        return Native.call("rm_special_fermi_dirac_half", false, x).doubleValue();
    }

    /** Calculate {@code fermi_dirac_half} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fermiDiracHalf(float x) {
        return Native.call("rm_special_fermi_dirac_half_f32", true, x).floatValue();
    }

    /** Calculate {@code fermi_dirac_three_halves} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fermiDiracThreeHalves(double x) {
        return Native.call("rm_special_fermi_dirac_three_halves", false, x).doubleValue();
    }

    /** Calculate {@code fermi_dirac_three_halves} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fermiDiracThreeHalves(float x) {
        return Native.call("rm_special_fermi_dirac_three_halves_f32", true, x).floatValue();
    }

    /** Calculate {@code bose_einstein} in double precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double boseEinstein(double s, double x) {
        return Native.call("rm_special_bose_einstein", false, s, x).doubleValue();
    }

    /** Calculate {@code bose_einstein} in float precision.
     * @param s finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float boseEinstein(float s, float x) {
        return Native.call("rm_special_bose_einstein_f32", true, s, x).floatValue();
    }

    /** Calculate {@code ln_hyp1f1} in double precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return the value ln|M| and the sign, in this order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] lnHyp1f1(double a, double b, double x) {
        return ((double[]) Native.buffer("rm_special_ln_hyp1f1", false, false, 2, a, b, x));
    }

    /** Calculate {@code ln_hyp1f1} in float precision.
     * @param a finite, dimensionless argument; see the user page for its domain
     * @param b finite, dimensionless argument; see the user page for its domain
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return the value ln|M| and the sign, in this order
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] lnHyp1f1(float a, float b, float x) {
        return ((float[]) Native.buffer("rm_special_ln_hyp1f1_f32", true, false, 2, a, b, x));
    }

    /** Calculate {@code lambert_w0} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertW0(double x) {
        return Native.call("rm_special_lambert_w0", false, x).doubleValue();
    }

    /** Calculate {@code lambert_w0} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertW0(float x) {
        return Native.call("rm_special_lambert_w0_f32", true, x).floatValue();
    }

    /** Calculate {@code lambert_wm1} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertWm1(double x) {
        return Native.call("rm_special_lambert_wm1", false, x).doubleValue();
    }

    /** Calculate {@code lambert_wm1} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertWm1(float x) {
        return Native.call("rm_special_lambert_wm1_f32", true, x).floatValue();
    }

    /** Calculate {@code wright_omega} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double wrightOmega(double x) {
        return Native.call("rm_special_wright_omega", false, x).doubleValue();
    }

    /** Calculate {@code wright_omega} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float wrightOmega(float x) {
        return Native.call("rm_special_wright_omega_f32", true, x).floatValue();
    }

    /** Calculate {@code lambert_w0_prime} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertW0Prime(double x) {
        return Native.call("rm_special_lambert_w0_prime", false, x).doubleValue();
    }

    /** Calculate {@code lambert_w0_prime} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertW0Prime(float x) {
        return Native.call("rm_special_lambert_w0_prime_f32", true, x).floatValue();
    }

    /** Calculate {@code lambert_wm1_prime} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertWm1Prime(double x) {
        return Native.call("rm_special_lambert_wm1_prime", false, x).doubleValue();
    }

    /** Calculate {@code lambert_wm1_prime} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertWm1Prime(float x) {
        return Native.call("rm_special_lambert_wm1_prime_f32", true, x).floatValue();
    }

    /** Calculate {@code wright_omega_prime} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double wrightOmegaPrime(double x) {
        return Native.call("rm_special_wright_omega_prime", false, x).doubleValue();
    }

    /** Calculate {@code wright_omega_prime} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float wrightOmegaPrime(float x) {
        return Native.call("rm_special_wright_omega_prime_f32", true, x).floatValue();
    }

    /** Calculate {@code lambert_w0_branch} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertW0Branch(double p) {
        return Native.call("rm_special_lambert_w0_branch", false, p).doubleValue();
    }

    /** Calculate {@code lambert_w0_branch} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertW0Branch(float p) {
        return Native.call("rm_special_lambert_w0_branch_f32", true, p).floatValue();
    }

    /** Calculate {@code lambert_wm1_branch} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertWm1Branch(double p) {
        return Native.call("rm_special_lambert_wm1_branch", false, p).doubleValue();
    }

    /** Calculate {@code lambert_wm1_branch} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertWm1Branch(float p) {
        return Native.call("rm_special_lambert_wm1_branch_f32", true, p).floatValue();
    }

    /** Calculate {@code lambert_w0_prime_branch} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertW0PrimeBranch(double p) {
        return Native.call("rm_special_lambert_w0_prime_branch", false, p).doubleValue();
    }

    /** Calculate {@code lambert_w0_prime_branch} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertW0PrimeBranch(float p) {
        return Native.call("rm_special_lambert_w0_prime_branch_f32", true, p).floatValue();
    }

    /** Calculate {@code lambert_wm1_prime_branch} in double precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double lambertWm1PrimeBranch(double p) {
        return Native.call("rm_special_lambert_wm1_prime_branch", false, p).doubleValue();
    }

    /** Calculate {@code lambert_wm1_prime_branch} in float precision.
     * @param p finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float lambertWm1PrimeBranch(float p) {
        return Native.call("rm_special_lambert_wm1_prime_branch_f32", true, p).floatValue();
    }

    /** Calculate {@code faddeeva_w} in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] faddeevaW(double re, double im) {
        return ((double[]) Native.buffer("rm_special_faddeeva_w", false, false, 2, re, im));
    }

    /** Calculate {@code faddeeva_w} in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] faddeevaW(float re, float im) {
        return ((float[]) Native.buffer("rm_special_faddeeva_w_f32", true, false, 2, re, im));
    }

    /** Calculate {@code erf_complex} in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] erfComplex(double re, double im) {
        return ((double[]) Native.buffer("rm_special_erf_complex", false, false, 2, re, im));
    }

    /** Calculate {@code erf_complex} in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] erfComplex(float re, float im) {
        return ((float[]) Native.buffer("rm_special_erf_complex_f32", true, false, 2, re, im));
    }

    /** Calculate {@code erfc_complex} in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] erfcComplex(double re, double im) {
        return ((double[]) Native.buffer("rm_special_erfc_complex", false, false, 2, re, im));
    }

    /** Calculate {@code erfc_complex} in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] erfcComplex(float re, float im) {
        return ((float[]) Native.buffer("rm_special_erfc_complex_f32", true, false, 2, re, im));
    }

    /** Calculate {@code erfi_complex} in double precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] erfiComplex(double re, double im) {
        return ((double[]) Native.buffer("rm_special_erfi_complex", false, false, 2, re, im));
    }

    /** Calculate {@code erfi_complex} in float precision.
     * @param re finite, dimensionless argument; see the user page for its domain
     * @param im finite, dimensionless argument; see the user page for its domain
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] erfiComplex(float re, float im) {
        return ((float[]) Native.buffer("rm_special_erfi_complex_f32", true, false, 2, re, im));
    }

    /** Calculate {@code voigt_profile} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double voigtProfile(double x, double sigma, double gamma) {
        return Native.call("rm_special_voigt_profile", false, x, sigma, gamma).doubleValue();
    }

    /** Calculate {@code voigt_profile} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float voigtProfile(float x, float sigma, float gamma) {
        return Native.call("rm_special_voigt_profile_f32", true, x, sigma, gamma).floatValue();
    }

    /** Calculate {@code voigt_profile_dx} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double voigtProfileDx(double x, double sigma, double gamma) {
        return Native.call("rm_special_voigt_profile_dx", false, x, sigma, gamma).doubleValue();
    }

    /** Calculate {@code voigt_profile_dx} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float voigtProfileDx(float x, float sigma, float gamma) {
        return Native.call("rm_special_voigt_profile_dx_f32", true, x, sigma, gamma).floatValue();
    }

    /** Calculate {@code voigt_profile_dsigma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double voigtProfileDsigma(double x, double sigma, double gamma) {
        return Native.call("rm_special_voigt_profile_dsigma", false, x, sigma, gamma).doubleValue();
    }

    /** Calculate {@code voigt_profile_dsigma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float voigtProfileDsigma(float x, float sigma, float gamma) {
        return Native.call("rm_special_voigt_profile_dsigma_f32", true, x, sigma, gamma).floatValue();
    }

    /** Calculate {@code voigt_profile_dgamma} in double precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double voigtProfileDgamma(double x, double sigma, double gamma) {
        return Native.call("rm_special_voigt_profile_dgamma", false, x, sigma, gamma).doubleValue();
    }

    /** Calculate {@code voigt_profile_dgamma} in float precision.
     * @param x finite, dimensionless argument; see the user page for its domain
     * @param sigma finite, dimensionless argument; see the user page for its domain
     * @param gamma finite, dimensionless argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float voigtProfileDgamma(float x, float sigma, float gamma) {
        return Native.call("rm_special_voigt_profile_dgamma_f32", true, x, sigma, gamma).floatValue();
    }

    /** Calculate {@code fresnel_c} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fresnelC(double x) {
        return Native.call("rm_special_fresnel_c", false, x).doubleValue();
    }

    /** Calculate {@code fresnel_c} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fresnelC(float x) {
        return Native.call("rm_special_fresnel_c_f32", true, x).floatValue();
    }

    /** Calculate {@code fresnel_s} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fresnelS(double x) {
        return Native.call("rm_special_fresnel_s", false, x).doubleValue();
    }

    /** Calculate {@code fresnel_s} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fresnelS(float x) {
        return Native.call("rm_special_fresnel_s_f32", true, x).floatValue();
    }

    /** Calculate {@code fresnel_f} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fresnelF(double x) {
        return Native.call("rm_special_fresnel_f", false, x).doubleValue();
    }

    /** Calculate {@code fresnel_f} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fresnelF(float x) {
        return Native.call("rm_special_fresnel_f_f32", true, x).floatValue();
    }

    /** Calculate {@code fresnel_g} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double fresnelG(double x) {
        return Native.call("rm_special_fresnel_g", false, x).doubleValue();
    }

    /** Calculate {@code fresnel_g} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float fresnelG(float x) {
        return Native.call("rm_special_fresnel_g_f32", true, x).floatValue();
    }

    /** Calculate {@code sin_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double sinIntegral(double x) {
        return Native.call("rm_special_sin_integral", false, x).doubleValue();
    }

    /** Calculate {@code sin_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float sinIntegral(float x) {
        return Native.call("rm_special_sin_integral_f32", true, x).floatValue();
    }

    /** Calculate {@code sin_integral_si} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double sinIntegralSi(double x) {
        return Native.call("rm_special_sin_integral_si", false, x).doubleValue();
    }

    /** Calculate {@code sin_integral_si} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float sinIntegralSi(float x) {
        return Native.call("rm_special_sin_integral_si_f32", true, x).floatValue();
    }

    /** Calculate {@code cos_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double cosIntegral(double x) {
        return Native.call("rm_special_cos_integral", false, x).doubleValue();
    }

    /** Calculate {@code cos_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float cosIntegral(float x) {
        return Native.call("rm_special_cos_integral_f32", true, x).floatValue();
    }

    /** Calculate {@code cos_integral_cin} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double cosIntegralCin(double x) {
        return Native.call("rm_special_cos_integral_cin", false, x).doubleValue();
    }

    /** Calculate {@code cos_integral_cin} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float cosIntegralCin(float x) {
        return Native.call("rm_special_cos_integral_cin_f32", true, x).floatValue();
    }

    /** Calculate {@code sinh_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double sinhIntegral(double x) {
        return Native.call("rm_special_sinh_integral", false, x).doubleValue();
    }

    /** Calculate {@code sinh_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float sinhIntegral(float x) {
        return Native.call("rm_special_sinh_integral_f32", true, x).floatValue();
    }

    /** Calculate {@code cosh_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double coshIntegral(double x) {
        return Native.call("rm_special_cosh_integral", false, x).doubleValue();
    }

    /** Calculate {@code cosh_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float coshIntegral(float x) {
        return Native.call("rm_special_cosh_integral_f32", true, x).floatValue();
    }

    /** Calculate {@code trig_integral_f} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double trigIntegralF(double x) {
        return Native.call("rm_special_trig_integral_f", false, x).doubleValue();
    }

    /** Calculate {@code trig_integral_f} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float trigIntegralF(float x) {
        return Native.call("rm_special_trig_integral_f_f32", true, x).floatValue();
    }

    /** Calculate {@code trig_integral_g} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double trigIntegralG(double x) {
        return Native.call("rm_special_trig_integral_g", false, x).doubleValue();
    }

    /** Calculate {@code trig_integral_g} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float trigIntegralG(float x) {
        return Native.call("rm_special_trig_integral_g_f32", true, x).floatValue();
    }

    /** Calculate {@code expint_ein} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double expintEin(double x) {
        return Native.call("rm_special_expint_ein", false, x).doubleValue();
    }

    /** Calculate {@code expint_ein} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float expintEin(float x) {
        return Native.call("rm_special_expint_ein_f32", true, x).floatValue();
    }

    /** Calculate {@code expint_ei} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double expintEi(double x) {
        return Native.call("rm_special_expint_ei", false, x).doubleValue();
    }

    /** Calculate {@code expint_ei} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float expintEi(float x) {
        return Native.call("rm_special_expint_ei_f32", true, x).floatValue();
    }

    /** Calculate {@code expint_ei_scaled} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double expintEiScaled(double x) {
        return Native.call("rm_special_expint_ei_scaled", false, x).doubleValue();
    }

    /** Calculate {@code expint_ei_scaled} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float expintEiScaled(float x) {
        return Native.call("rm_special_expint_ei_scaled_f32", true, x).floatValue();
    }

    /** Calculate {@code log_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double logIntegral(double x) {
        return Native.call("rm_special_log_integral", false, x).doubleValue();
    }

    /** Calculate {@code log_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float logIntegral(float x) {
        return Native.call("rm_special_log_integral_f32", true, x).floatValue();
    }

    /** Calculate {@code log_integral_offset} in double precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double logIntegralOffset(double x) {
        return Native.call("rm_special_log_integral_offset", false, x).doubleValue();
    }

    /** Calculate {@code log_integral_offset} in float precision.
     * @param x argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float logIntegralOffset(float x) {
        return Native.call("rm_special_log_integral_offset_f32", true, x).floatValue();
    }

    /** Calculate {@code fresnel} in double precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] fresnel(double x) {
        return (double[]) Native.pair("rm_special_fresnel", false, x);
    }

    /** Calculate {@code fresnel} in float precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] fresnel(float x) {
        return (float[]) Native.pair("rm_special_fresnel_f32", true, x);
    }

    /** Calculate {@code sin_cos_integral} in double precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] sinCosIntegral(double x) {
        return (double[]) Native.pair("rm_special_sin_cos_integral", false, x);
    }

    /** Calculate {@code sin_cos_integral} in float precision.
     * @param x argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] sinCosIntegral(float x) {
        return (float[]) Native.pair("rm_special_sin_cos_integral_f32", true, x);
    }

    /** Calculate {@code log1pexp} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double log1pexp(double x) {
        return Native.call("rm_special_log1pexp", false, x).doubleValue();
    }

    /** Calculate {@code log1pexp} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float log1pexp(float x) {
        return Native.call("rm_special_log1pexp_f32", true, x).floatValue();
    }

    /** Calculate {@code log1mexp} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double log1mexp(double x) {
        return Native.call("rm_special_log1mexp", false, x).doubleValue();
    }

    /** Calculate {@code log1mexp} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float log1mexp(float x) {
        return Native.call("rm_special_log1mexp_f32", true, x).floatValue();
    }

    /** Calculate {@code logaddexp} in double precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double logaddexp(double a, double b) {
        return Native.call("rm_special_logaddexp", false, a, b).doubleValue();
    }

    /** Calculate {@code logaddexp} in float precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float logaddexp(float a, float b) {
        return Native.call("rm_special_logaddexp_f32", true, a, b).floatValue();
    }

    /** Calculate {@code logsubexp} in double precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double logsubexp(double a, double b) {
        return Native.call("rm_special_logsubexp", false, a, b).doubleValue();
    }

    /** Calculate {@code logsubexp} in float precision.
     * @param a real argument, dimensionless
     * @param b real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float logsubexp(float a, float b) {
        return Native.call("rm_special_logsubexp_f32", true, a, b).floatValue();
    }

    /** Calculate {@code logit} in double precision.
     * @param p real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double logit(double p) {
        return Native.call("rm_special_logit", false, p).doubleValue();
    }

    /** Calculate {@code logit} in float precision.
     * @param p real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float logit(float p) {
        return Native.call("rm_special_logit_f32", true, p).floatValue();
    }

    /** Calculate {@code expit} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double expit(double x) {
        return Native.call("rm_special_expit", false, x).doubleValue();
    }

    /** Calculate {@code expit} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float expit(float x) {
        return Native.call("rm_special_expit_f32", true, x).floatValue();
    }

    /** Calculate {@code log_expit} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double logExpit(double x) {
        return Native.call("rm_special_log_expit", false, x).doubleValue();
    }

    /** Calculate {@code log_expit} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float logExpit(float x) {
        return Native.call("rm_special_log_expit_f32", true, x).floatValue();
    }

    /** Calculate {@code xlogy} in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double xlogy(double x, double y) {
        return Native.call("rm_special_xlogy", false, x, y).doubleValue();
    }

    /** Calculate {@code xlogy} in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float xlogy(float x, float y) {
        return Native.call("rm_special_xlogy_f32", true, x, y).floatValue();
    }

    /** Calculate {@code xlog1py} in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double xlog1py(double x, double y) {
        return Native.call("rm_special_xlog1py", false, x, y).doubleValue();
    }

    /** Calculate {@code xlog1py} in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float xlog1py(float x, float y) {
        return Native.call("rm_special_xlog1py_f32", true, x, y).floatValue();
    }

    /** Calculate {@code entr} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double entr(double x) {
        return Native.call("rm_special_entr", false, x).doubleValue();
    }

    /** Calculate {@code entr} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float entr(float x) {
        return Native.call("rm_special_entr_f32", true, x).floatValue();
    }

    /** Calculate {@code rel_entr} in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double relEntr(double x, double y) {
        return Native.call("rm_special_rel_entr", false, x, y).doubleValue();
    }

    /** Calculate {@code rel_entr} in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float relEntr(float x, float y) {
        return Native.call("rm_special_rel_entr_f32", true, x, y).floatValue();
    }

    /** Calculate {@code sinc} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double sinc(double x) {
        return Native.call("rm_special_sinc", false, x).doubleValue();
    }

    /** Calculate {@code sinc} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float sinc(float x) {
        return Native.call("rm_special_sinc_f32", true, x).floatValue();
    }

    /** Calculate {@code sinc_pi} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double sincPi(double x) {
        return Native.call("rm_special_sinc_pi", false, x).doubleValue();
    }

    /** Calculate {@code sinc_pi} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float sincPi(float x) {
        return Native.call("rm_special_sinc_pi_f32", true, x).floatValue();
    }

    /** Calculate {@code cosm1} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double cosm1(double x) {
        return Native.call("rm_special_cosm1", false, x).doubleValue();
    }

    /** Calculate {@code cosm1} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float cosm1(float x) {
        return Native.call("rm_special_cosm1_f32", true, x).floatValue();
    }

    /** Calculate {@code exprel} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double exprel(double x) {
        return Native.call("rm_special_exprel", false, x).doubleValue();
    }

    /** Calculate {@code exprel} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float exprel(float x) {
        return Native.call("rm_special_exprel_f32", true, x).floatValue();
    }

    /** Calculate {@code powm1} in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double powm1(double x, double y) {
        return Native.call("rm_special_powm1", false, x, y).doubleValue();
    }

    /** Calculate {@code powm1} in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float powm1(float x, float y) {
        return Native.call("rm_special_powm1_f32", true, x, y).floatValue();
    }

    /** Calculate {@code sqrt1pm1} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double sqrt1pm1(double x) {
        return Native.call("rm_special_sqrt1pm1", false, x).doubleValue();
    }

    /** Calculate {@code sqrt1pm1} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float sqrt1pm1(float x) {
        return Native.call("rm_special_sqrt1pm1_f32", true, x).floatValue();
    }

    /** Calculate {@code log1pmx} in double precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double log1pmx(double x) {
        return Native.call("rm_special_log1pmx", false, x).doubleValue();
    }

    /** Calculate {@code log1pmx} in float precision.
     * @param x real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float log1pmx(float x) {
        return Native.call("rm_special_log1pmx_f32", true, x).floatValue();
    }

    /** Calculate {@code hypot3} in double precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @param z real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double hypot3(double x, double y, double z) {
        return Native.call("rm_special_hypot3", false, x, y, z).doubleValue();
    }

    /** Calculate {@code hypot3} in float precision.
     * @param x real argument, dimensionless
     * @param y real argument, dimensionless
     * @param z real argument, dimensionless
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float hypot3(float x, float y, float z) {
        return Native.call("rm_special_hypot3_f32", true, x, y, z).floatValue();
    }

    /** Calculate {@code logsumexp}: ln of the sum of e^x, without overflow.
     * @param x the values; an empty array gives negative infinity
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static double logsumexp(double[] x) {
        return ((double[]) Native.stable("rm_special_logsumexp", false, x, null))[0];
    }

    /** Calculate {@code logsumexp_weighted}: ln|sum(w e^x)| and the sign of the sum.
     * @param x the exponents
     * @param w the weights, as many as x
     * @return an array of two values: the log of the absolute value, and the sign
     * @throws SpecialException if the C library rejects an input
     */
    public static double[] logsumexpWeighted(double[] x, double[] w) {
        return (double[]) Native.stable("rm_special_logsumexp_weighted", false, x, w);
    }

    /** Calculate {@code logsumexp}: ln of the sum of e^x, without overflow.
     * @param x the values; an empty array gives negative infinity
     * @return function value
     * @throws SpecialException if the C library rejects an input
     */
    public static float logsumexp(float[] x) {
        return ((float[]) Native.stable("rm_special_logsumexp_f32", true, x, null))[0];
    }

    /** Calculate {@code logsumexp_weighted}: ln|sum(w e^x)| and the sign of the sum.
     * @param x the exponents
     * @param w the weights, as many as x
     * @return an array of two values: the log of the absolute value, and the sign
     * @throws SpecialException if the C library rejects an input
     */
    public static float[] logsumexpWeighted(float[] x, float[] w) {
        return (float[]) Native.stable("rm_special_logsumexp_weighted_f32", true, x, w);
    }

    /** Calculate {@code bessel_j_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJNu(double nu, double x) {
        return Native.call("rm_special_bessel_j_nu", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_j_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJNu(float nu, float x) {
        return Native.call("rm_special_bessel_j_nu_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_y_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselYNu(double nu, double x) {
        return Native.call("rm_special_bessel_y_nu", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_y_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselYNu(float nu, float x) {
        return Native.call("rm_special_bessel_y_nu_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_i_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselINu(double nu, double x) {
        return Native.call("rm_special_bessel_i_nu", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_i_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselINu(float nu, float x) {
        return Native.call("rm_special_bessel_i_nu_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_k_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselKNu(double nu, double x) {
        return Native.call("rm_special_bessel_k_nu", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_k_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselKNu(float nu, float x) {
        return Native.call("rm_special_bessel_k_nu_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_i_nu_scaled} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselINuScaled(double nu, double x) {
        return Native.call("rm_special_bessel_i_nu_scaled", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_i_nu_scaled} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselINuScaled(float nu, float x) {
        return Native.call("rm_special_bessel_i_nu_scaled_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_k_nu_scaled} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselKNuScaled(double nu, double x) {
        return Native.call("rm_special_bessel_k_nu_scaled", false, nu, x).doubleValue();
    }

    /** Calculate {@code bessel_k_nu_scaled} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselKNuScaled(float nu, float x) {
        return Native.call("rm_special_bessel_k_nu_scaled_f32", true, nu, x).floatValue();
    }

    /** Calculate {@code bessel_jy_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselJyNu(double nu, double x) {
        return (double[]) Native.pair("rm_special_bessel_jy_nu", false, nu, x);
    }

    /** Calculate {@code bessel_jy_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselJyNu(float nu, float x) {
        return (float[]) Native.pair("rm_special_bessel_jy_nu_f32", true, nu, x);
    }

    /** Calculate {@code bessel_ik_nu} in double precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselIkNu(double nu, double x) {
        return (double[]) Native.pair("rm_special_bessel_ik_nu", false, nu, x);
    }

    /** Calculate {@code bessel_ik_nu} in float precision.
     * @param nu order, a finite real number
     * @param x finite argument; see the user page for its domain
     * @return the pair of values in the order named by the C function
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselIkNu(float nu, float x) {
        return (float[]) Native.pair("rm_special_bessel_ik_nu_f32", true, nu, x);
    }

    /** Calculate {@code bessel_j_zero} in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJZero(long n, long k) {
        return Native.call("rm_special_bessel_j_zero", false, Native.unsigned(n), Native.unsigned(k)).doubleValue();
    }

    /** Calculate {@code bessel_j_zero} in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJZeroF32(long n, long k) {
        return Native.call("rm_special_bessel_j_zero_f32", true, Native.unsigned(n), Native.unsigned(k)).floatValue();
    }

    /** Calculate {@code bessel_y_zero} in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselYZero(long n, long k) {
        return Native.call("rm_special_bessel_y_zero", false, Native.unsigned(n), Native.unsigned(k)).doubleValue();
    }

    /** Calculate {@code bessel_y_zero} in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselYZeroF32(long n, long k) {
        return Native.call("rm_special_bessel_y_zero_f32", true, Native.unsigned(n), Native.unsigned(k)).floatValue();
    }

    /** Calculate {@code bessel_j_prime_zero} in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double besselJPrimeZero(long n, long k) {
        return Native.call("rm_special_bessel_j_prime_zero", false, Native.unsigned(n), Native.unsigned(k)).doubleValue();
    }

    /** Calculate {@code bessel_j_prime_zero} in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param k index of the zero, from 0 to 4294967295 (the C library supports 1 to 1000)
     * @return the k-th positive zero
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float besselJPrimeZeroF32(long n, long k) {
        return Native.call("rm_special_bessel_j_prime_zero_f32", true, Native.unsigned(n), Native.unsigned(k)).floatValue();
    }

    /** Calculate {@code bessel_j_zeros} in double precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] besselJZeros(long n, double[] out) {
        double[] zeros = (double[]) Native.buffer("rm_special_bessel_j_zeros", false, true, out.length, Native.unsigned(n));
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code bessel_j_zeros} in float precision.
     * @param n order, from 0 to 4294967295 (the C library supports 0 to 100)
     * @param out array to fill with the zeros, nearest to 0 first; its length is the count
     * @return the array that was passed
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] besselJZeros(long n, float[] out) {
        float[] zeros = (float[]) Native.buffer("rm_special_bessel_j_zeros_f32", true, true, out.length, Native.unsigned(n));
        System.arraycopy(zeros, 0, out, 0, out.length);
        return out;
    }

    /** Calculate {@code zeta_complex} in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] zetaComplex(double re, double im) {
        return ((double[]) Native.buffer("rm_special_zeta_complex", false, false, 2, re, im));
    }

    /** Calculate {@code zeta_complex} in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] zetaComplex(float re, float im) {
        return ((float[]) Native.buffer("rm_special_zeta_complex_f32", true, false, 2, re, im));
    }

    /** Calculate {@code hurwitz_zeta_complex} in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param a finite shift, greater than 0
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] hurwitzZetaComplex(double re, double im, double a) {
        return ((double[]) Native.buffer("rm_special_hurwitz_zeta_complex", false, false, 2, re, im, a));
    }

    /** Calculate {@code hurwitz_zeta_complex} in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param a finite shift, greater than 0
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] hurwitzZetaComplex(float re, float im, float a) {
        return ((float[]) Native.buffer("rm_special_hurwitz_zeta_complex_f32", true, false, 2, re, im, a));
    }

    /** Calculate {@code riemann_siegel_theta} in double precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double riemannSiegelTheta(double t) {
        return Native.call("rm_special_riemann_siegel_theta", false, t).doubleValue();
    }

    /** Calculate {@code riemann_siegel_theta} in float precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float riemannSiegelTheta(float t) {
        return Native.call("rm_special_riemann_siegel_theta_f32", true, t).floatValue();
    }

    /** Calculate {@code hardy_z} in double precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double hardyZ(double t) {
        return Native.call("rm_special_hardy_z", false, t).doubleValue();
    }

    /** Calculate {@code hardy_z} in float precision.
     * @param t finite real number
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float hardyZ(float t) {
        return Native.call("rm_special_hardy_z_f32", true, t).floatValue();
    }

    /** Calculate {@code gram_point} in double precision.
     * @param n index of the Gram point, from -1 upward
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double gramPoint(int n) {
        return Native.call("rm_special_gram_point", false, n).doubleValue();
    }

    /** Calculate {@code gram_point} in float precision.
     * @param n index of the Gram point, from -1 upward
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float gramPointFloat(int n) {
        return Native.call("rm_special_gram_point_f32", true, n).floatValue();
    }

    /** Calculate {@code zeta_zero} in double precision.
     * @param n unsigned 32-bit index of the zero, from 1
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double zetaZero(long n) {
        return Native.call("rm_special_zeta_zero", false, Native.unsigned(n)).doubleValue();
    }

    /** Calculate {@code zeta_zero} in float precision.
     * @param n unsigned 32-bit index of the zero, from 1
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float zetaZeroFloat(long n) {
        return Native.call("rm_special_zeta_zero_f32", true, Native.unsigned(n)).floatValue();
    }

    /** Calculate {@code stieltjes_gamma} in double precision.
     * @param k unsigned 32-bit order, from 0
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double stieltjesGamma(long k) {
        return Native.call("rm_special_stieltjes_gamma", false, Native.unsigned(k)).doubleValue();
    }

    /** Calculate {@code stieltjes_gamma} in float precision.
     * @param k unsigned 32-bit order, from 0
     * @return function value
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float stieltjesGammaFloat(long k) {
        return Native.call("rm_special_stieltjes_gamma_f32", true, Native.unsigned(k)).floatValue();
    }

    /** Calculate {@code dirichlet_l} in double precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] dirichletL(double re, double im, long q, long n) {
        return ((double[]) Native.buffer("rm_special_dirichlet_l", false, false, 2, re, im, Native.unsigned(q), Native.unsigned(n)));
    }

    /** Calculate {@code dirichlet_character_value} in double precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @param m unsigned 32-bit integer at which the character is evaluated
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static double[] dirichletCharacterValue(long q, long n, long m) {
        return ((double[]) Native.buffer("rm_special_dirichlet_character_value", false, false, 2, Native.unsigned(q), Native.unsigned(n), Native.unsigned(m)));
    }

    /** Calculate {@code dirichlet_l} in float precision.
     * @param re finite real part of s
     * @param im finite imaginary part of s
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] dirichletL(float re, float im, long q, long n) {
        return ((float[]) Native.buffer("rm_special_dirichlet_l_f32", true, false, 2, re, im, Native.unsigned(q), Native.unsigned(n)));
    }

    /** Calculate {@code dirichlet_character_value} in float precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @param m unsigned 32-bit integer at which the character is evaluated
     * @return real and imaginary part
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static float[] dirichletCharacterValueFloat(long q, long n, long m) {
        return ((float[]) Native.buffer("rm_special_dirichlet_character_value_f32", true, false, 2, Native.unsigned(q), Native.unsigned(n), Native.unsigned(m)));
    }

    /** Calculate {@code dirichlet_character_info} in integer precision.
     * @param q unsigned 32-bit modulus of the character
     * @param n unsigned 32-bit Conrey number of the character
     * @return four values: 1 if principal, 1 if even, the order, the conductor
     * @throws SpecialException if the C library rejects an input or cannot return a value
     */
    public static long[] dirichletCharacterInfo(long q, long n) {
        return Native.info(Native.unsigned(q), Native.unsigned(n));
    }

    /** Calculate a whole column with one call into the C library. Each row uses the plain function
     * of the same name. A column of length 1 is used for every row. A bad row has NaN in the value
     * and a status that is not 0.
     * @param name the C name of the function, for example {@code "ln_gamma"}
     * @param columns one column for each input of the function
     * @return the value column and the status column
     * @throws SpecialException if the call itself is wrong: unknown name, wrong number of columns,
     *         or columns of other lengths
     */
    public static BulkResult callArray(String name, double[]... columns) {
        return Native.callBatch(name, columns);
    }

    /** The second bulk call: {@link #callArray} with statistics. The C library calls the function for
     * every row and counts the results into {@code stats}, in one call. {@link #callArray} does not change.
     * @param name the C name of the function, for example {@code "erf"}
     * @param stats the statistics to count into; pass the same object to continue over chunks
     * @param firstRow the number of the first row of this call in the whole file
     * @param values false leaves the value column empty when only the statistics are wanted
     * @param columns one column for each input of the function
     * @return the value column and the status column
     * @throws SpecialException if the call itself is wrong
     */
    public static BulkResult callArrayStats(String name, BulkStatistics stats, long firstRow, boolean values,
            double[]... columns) {
        return Native.callBatchStats(name, columns, stats, firstRow, values);
    }

    /**
     * Calculates {@code besselINu} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselINu(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_i_nu_u", null, nu, x);
    }

    /**
     * Calculates {@code besselINuScaled} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselINuScaled(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_i_nu_scaled_u", null, nu, x);
    }

    /**
     * Calculates {@code besselJNu} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselJNu(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_j_nu_u", null, nu, x);
    }

    /**
     * Calculates {@code besselKNu} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselKNu(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_k_nu_u", null, nu, x);
    }

    /**
     * Calculates {@code besselKNuScaled} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselKNuScaled(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_k_nu_scaled_u", null, nu, x);
    }

    /**
     * Calculates {@code besselYNu} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param nu the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult besselYNu(Measured nu, Measured x) {
        return Native.measuredCall(new String[] {"nu", "x"}, "rm_special_bessel_y_nu_u", null, nu, x);
    }

    /**
     * Calculates {@code boseEinstein} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult boseEinstein(Measured s, Measured x) {
        return Native.measuredCall(new String[] {"s", "x"}, "rm_special_bose_einstein_u", null, s, x);
    }

    /**
     * Calculates {@code cosIntegral} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult cosIntegral(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_cos_integral_u", null, x);
    }

    /**
     * Calculates {@code coshIntegral} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult coshIntegral(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_cosh_integral_u", null, x);
    }

    /**
     * Calculates {@code expintEi} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expintEi(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_expint_ei_u", null, x);
    }

    /**
     * Calculates {@code expintEiScaled} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expintEiScaled(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_expint_ei_scaled_u", null, x);
    }

    /**
     * Calculates {@code expintEin} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expintEin(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_expint_ein_u", null, x);
    }

    /**
     * Calculates {@code expit} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult expit(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_expit_u", null, x);
    }

    /**
     * Calculates {@code exprel} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult exprel(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_exprel_u", null, x);
    }

    /**
     * Calculates {@code fermiDirac} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult fermiDirac(Measured s, Measured x) {
        return Native.measuredCall(new String[] {"s", "x"}, "rm_special_fermi_dirac_u", null, s, x);
    }

    /**
     * Calculates {@code fresnelC} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult fresnelC(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_fresnel_c_u", null, x);
    }

    /**
     * Calculates {@code fresnelS} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult fresnelS(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_fresnel_s_u", null, x);
    }

    /**
     * Calculates {@code hyp1f1} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult hyp1f1(Measured a, Measured b, Measured x) {
        return Native.measuredCall(new String[] {"a", "b", "x"}, "rm_special_hyp1f1_u", null, a, b, x);
    }

    /**
     * Calculates {@code hyperu} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param a the measured argument
     * @param b the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult hyperu(Measured a, Measured b, Measured x) {
        return Native.measuredCall(new String[] {"a", "b", "x"}, "rm_special_hyperu_u", null, a, b, x);
    }

    /**
     * Calculates {@code lambertW0} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lambertW0(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_lambert_w0_u", null, x);
    }

    /**
     * Calculates {@code lambertWm1} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult lambertWm1(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_lambert_wm1_u", null, x);
    }

    /**
     * Calculates {@code log1pexp} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult log1pexp(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_log1pexp_u", null, x);
    }

    /**
     * Calculates {@code logIntegral} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult logIntegral(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_log_integral_u", null, x);
    }

    /**
     * Calculates {@code logIntegralOffset} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult logIntegralOffset(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_log_integral_offset_u", null, x);
    }

    /**
     * Calculates {@code logit} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param p the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult logit(Measured p) {
        return Native.measuredCall(new String[] {"p"}, "rm_special_logit_u", null, p);
    }

    /**
     * Calculates {@code polylog} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param s the measured argument
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult polylog(Measured s, Measured x) {
        return Native.measuredCall(new String[] {"s", "x"}, "rm_special_polylog_u", null, s, x);
    }

    /**
     * Calculates {@code sinIntegral} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult sinIntegral(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_sin_integral_u", null, x);
    }

    /**
     * Calculates {@code sinc} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult sinc(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_sinc_u", null, x);
    }

    /**
     * Calculates {@code sinhIntegral} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult sinhIntegral(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_sinh_integral_u", null, x);
    }

    /**
     * Calculates {@code voigtProfile} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param sigma the measured argument
     * @param gamma the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult voigtProfile(Measured x, Measured sigma, Measured gamma) {
        return Native.measuredCall(new String[] {"x", "sigma", "gamma"}, "rm_special_voigt_profile_u", null, x, sigma, gamma);
    }

    /**
     * Calculates {@code wrightOmega} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult wrightOmega(Measured x) {
        return Native.measuredCall(new String[] {"x"}, "rm_special_wright_omega_u", null, x);
    }

    /**
     * Calculates {@code xlogy} with uncertainty.
     * The value has the same bits as the plain call. A near_limit input gives a warning; a jump
     * in the only output throws.
     * @param x the measured argument
     * @param y the measured argument
     * @return the result with value, stdDev, warnings and, when available, the gradient
     * @throws SpecialException when an input is invalid or the only output is unavailable
     */
    public static MeasuredResult xlogy(Measured x, Measured y) {
        return Native.measuredCall(new String[] {"x", "y"}, "rm_special_xlogy_u", null, x, y);
    }
}
