package com.ricemath.special;

/** Real special functions backed by the C library. Arguments and results are
 * dimensionless. Every call owns and closes its native output storage.
 * See the Java user page for domains, definitions and examples.
 */
public final class Special {
    private Special() {}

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
}
