<?php
// DO NOT EDIT. Made by python3 -I tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Special;

use FFI;

/** The special functions: one static method for each C function. */
final class Special
{
    /** Call `rm_special_gamma`. */
    public static function gamma(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_f32`. */
    public static function gammaF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_gamma`. */
    public static function lnGamma(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_gamma($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_gamma_f32`. */
    public static function lnGammaF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_gamma_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_sign`. */
    public static function gammaSign(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_sign($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_sign_f32`. */
    public static function gammaSignF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_sign_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_digamma`. */
    public static function digamma(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_digamma($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_digamma_f32`. */
    public static function digammaF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_digamma_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trigamma`. */
    public static function trigamma(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_trigamma($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trigamma_f32`. */
    public static function trigammaF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_trigamma_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf`. */
    public static function erf(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erf($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf_f32`. */
    public static function erfF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erf_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc`. */
    public static function erfc(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfc($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc_f32`. */
    public static function erfcF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfc_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfcx`. */
    public static function erfcx(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfcx($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfcx_f32`. */
    public static function erfcxF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfcx_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dawson`. */
    public static function dawson(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_dawson($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dawson_f32`. */
    public static function dawsonF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_dawson_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf_inv`. */
    public static function erfInv(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erf_inv($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf_inv_f32`. */
    public static function erfInvF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erf_inv_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc_inv`. */
    public static function erfcInv(float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfc_inv($q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc_inv_f32`. */
    public static function erfcInvF32(float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfc_inv_f32($q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta`. */
    public static function beta(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_beta($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_f32`. */
    public static function betaF32(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_beta_f32($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_beta`. */
    public static function lnBeta(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_beta($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_beta_f32`. */
    public static function lnBetaF32(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_beta_f32($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_ratio`. */
    public static function gammaRatio(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_ratio($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_ratio_f32`. */
    public static function gammaRatioF32(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_ratio_f32($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_pochhammer`. */
    public static function pochhammer(float $x, float $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_pochhammer($x, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_pochhammer_f32`. */
    public static function pochhammerF32(float $x, float $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_pochhammer_f32($x, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_p`. */
    public static function gammaP(float $a, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_p($a, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_p_f32`. */
    public static function gammaPF32(float $a, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_p_f32($a, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_q`. */
    public static function gammaQ(float $a, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_q($a, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_q_f32`. */
    public static function gammaQF32(float $a, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_q_f32($a, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_p_inv`. */
    public static function gammaPInv(float $a, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_p_inv($a, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_p_inv_f32`. */
    public static function gammaPInvF32(float $a, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_p_inv_f32($a, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_q_inv`. */
    public static function gammaQInv(float $a, float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_q_inv($a, $q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_q_inv_f32`. */
    public static function gammaQInvF32(float $a, float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_q_inv_f32($a, $q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc`. */
    public static function betaInc(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_beta_inc($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc_f32`. */
    public static function betaIncF32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_beta_inc_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc_inv`. */
    public static function betaIncInv(float $a, float $b, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_beta_inc_inv($a, $b, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc_inv_f32`. */
    public static function betaIncInvF32(float $a, float $b, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_beta_inc_inv_f32($a, $b, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi2_cdf`. */
    public static function chi2Cdf(float $x, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_chi2_cdf($x, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi2_cdf_f32`. */
    public static function chi2CdfF32(float $x, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_chi2_cdf_f32($x, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi2_sf`. */
    public static function chi2Sf(float $x, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_chi2_sf($x, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi2_sf_f32`. */
    public static function chi2SfF32(float $x, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_chi2_sf_f32($x, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi_square_quantile`. */
    public static function chiSquareQuantile(float $p, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_chi_square_quantile($p, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi_square_quantile_f32`. */
    public static function chiSquareQuantileF32(float $p, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_chi_square_quantile_f32($p, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi_square_quantile_upper`. */
    public static function chiSquareQuantileUpper(float $q, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_chi_square_quantile_upper($q, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_chi_square_quantile_upper_f32`. */
    public static function chiSquareQuantileUpperF32(float $q, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_chi_square_quantile_upper_f32($q, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_poisson_cdf`. */
    public static function poissonCdf(float $k, float $mean): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_poisson_cdf($k, $mean, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_poisson_cdf_f32`. */
    public static function poissonCdfF32(float $k, float $mean): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_poisson_cdf_f32($k, $mean, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_poisson_sf`. */
    public static function poissonSf(float $k, float $mean): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_poisson_sf($k, $mean, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_poisson_sf_f32`. */
    public static function poissonSfF32(float $k, float $mean): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_poisson_sf_f32($k, $mean, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_sf`. */
    public static function studentTSf(float $t, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_student_t_sf($t, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_sf_f32`. */
    public static function studentTSfF32(float $t, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_student_t_sf_f32($t, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_ppf`. */
    public static function studentTPpf(float $p, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_student_t_ppf($p, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_ppf_f32`. */
    public static function studentTPpfF32(float $p, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_student_t_ppf_f32($p, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_two_sided_quantile`. */
    public static function studentTTwoSidedQuantile(float $confidence, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_student_t_two_sided_quantile($confidence, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_two_sided_quantile_f32`. */
    public static function studentTTwoSidedQuantileF32(float $confidence, float $df): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_student_t_two_sided_quantile_f32($confidence, $df, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_cdf`. */
    public static function gammaDistCdf(float $x, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_dist_cdf($x, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_cdf_f32`. */
    public static function gammaDistCdfF32(float $x, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_dist_cdf_f32($x, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_sf`. */
    public static function gammaDistSf(float $x, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_dist_sf($x, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_sf_f32`. */
    public static function gammaDistSfF32(float $x, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_dist_sf_f32($x, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_quantile`. */
    public static function gammaDistQuantile(float $p, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gamma_dist_quantile($p, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gamma_dist_quantile_f32`. */
    public static function gammaDistQuantileF32(float $p, float $shape, float $scale): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gamma_dist_quantile_f32($p, $shape, $scale, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_quantile`. */
    public static function fQuantile(float $p, float $d1, float $d2): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_f_quantile($p, $d1, $d2, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_quantile_f32`. */
    public static function fQuantileF32(float $p, float $d1, float $d2): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_f_quantile_f32($p, $d1, $d2, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_quantile_upper`. */
    public static function fQuantileUpper(float $q, float $d1, float $d2): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_f_quantile_upper($q, $d1, $d2, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_quantile_upper_f32`. */
    public static function fQuantileUpperF32(float $q, float $d1, float $d2): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_f_quantile_upper_f32($q, $d1, $d2, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial_sf`. */
    public static function binomialSf(float $k, float $n, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_binomial_sf($k, $n, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial_sf_f32`. */
    public static function binomialSfF32(float $k, float $n, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_binomial_sf_f32($k, $n, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_neg_binomial_cdf`. */
    public static function negBinomialCdf(float $k, float $r, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_neg_binomial_cdf($k, $r, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_neg_binomial_cdf_f32`. */
    public static function negBinomialCdfF32(float $k, float $r, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_neg_binomial_cdf_f32($k, $r, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1pexp`. */
    public static function log1pexp(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log1pexp($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1pexp_f32`. */
    public static function log1pexpF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log1pexp_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1mexp`. */
    public static function log1mexp(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log1mexp($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1mexp_f32`. */
    public static function log1mexpF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log1mexp_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logaddexp`. */
    public static function logaddexp(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_logaddexp($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logaddexp_f32`. */
    public static function logaddexpF32(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_logaddexp_f32($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logsubexp`. */
    public static function logsubexp(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_logsubexp($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logsubexp_f32`. */
    public static function logsubexpF32(float $a, float $b): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_logsubexp_f32($a, $b, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logit`. */
    public static function logit(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_logit($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logit_f32`. */
    public static function logitF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_logit_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expit`. */
    public static function expit(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expit($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expit_f32`. */
    public static function expitF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expit_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_expit`. */
    public static function logExpit(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log_expit($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_expit_f32`. */
    public static function logExpitF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log_expit_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_xlogy`. */
    public static function xlogy(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_xlogy($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_xlogy_f32`. */
    public static function xlogyF32(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_xlogy_f32($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_xlog1py`. */
    public static function xlog1py(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_xlog1py($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_xlog1py_f32`. */
    public static function xlog1pyF32(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_xlog1py_f32($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_entr`. */
    public static function entr(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_entr($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_entr_f32`. */
    public static function entrF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_entr_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_rel_entr`. */
    public static function relEntr(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_rel_entr($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_rel_entr_f32`. */
    public static function relEntrF32(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_rel_entr_f32($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinc`. */
    public static function sinc(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sinc($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinc_f32`. */
    public static function sincF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sinc_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinc_pi`. */
    public static function sincPi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sinc_pi($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinc_pi_f32`. */
    public static function sincPiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sinc_pi_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cosm1`. */
    public static function cosm1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_cosm1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cosm1_f32`. */
    public static function cosm1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_cosm1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_exprel`. */
    public static function exprel(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_exprel($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_exprel_f32`. */
    public static function exprelF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_exprel_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_powm1`. */
    public static function powm1(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_powm1($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_powm1_f32`. */
    public static function powm1F32(float $x, float $y): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_powm1_f32($x, $y, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sqrt1pm1`. */
    public static function sqrt1pm1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sqrt1pm1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sqrt1pm1_f32`. */
    public static function sqrt1pm1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sqrt1pm1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1pmx`. */
    public static function log1pmx(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log1pmx($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log1pmx_f32`. */
    public static function log1pmxF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log1pmx_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hypot3`. */
    public static function hypot3(float $x, float $y, float $z): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hypot3($x, $y, $z, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hypot3_f32`. */
    public static function hypot3F32(float $x, float $y, float $z): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hypot3_f32($x, $y, $z, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logsumexp`. */
    public static function logsumexp(array $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_len = count($x);
        $xC = Native::numbers($_ffi, 'double', $x);
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_logsumexp($xC, $_len, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logsumexp_f32`. */
    public static function logsumexpF32(array $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_len = count($x);
        $xC = Native::numbers($_ffi, 'float', $x);
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_logsumexp_f32($xC, $_len, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_logsumexp_weighted`. */
    public static function logsumexpWeighted(array $x, array $w): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_len = count($x);
        $xC = Native::numbers($_ffi, 'double', $x);
        $_len = count($w);
        $wC = Native::numbers($_ffi, 'double', $w);
        $outC = $_ffi->new('double[1]');
        $signC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_logsumexp_weighted($xC, $wC, $_len, $outC, $signC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outC[0], $signC[0]];
    }

    /** Call `rm_special_logsumexp_weighted_f32`. */
    public static function logsumexpWeightedF32(array $x, array $w): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_len = count($x);
        $xC = Native::numbers($_ffi, 'float', $x);
        $_len = count($w);
        $wC = Native::numbers($_ffi, 'float', $w);
        $outC = $_ffi->new('float[1]');
        $signC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_logsumexp_weighted_f32($xC, $wC, $_len, $outC, $signC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outC[0], $signC[0]];
    }

    /** Call `rm_special_erfi`. */
    public static function erfi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfi($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfi_f32`. */
    public static function erfiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfi_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_erfc`. */
    public static function lnErfc(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_erfc($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_erfc_f32`. */
    public static function lnErfcF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_erfc_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_cdf`. */
    public static function normalCdf(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_normal_cdf($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_cdf_f32`. */
    public static function normalCdfF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_normal_cdf_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_normal_cdf`. */
    public static function lnNormalCdf(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_normal_cdf($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_normal_cdf_f32`. */
    public static function lnNormalCdfF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_normal_cdf_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_quantile`. */
    public static function normalQuantile(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_normal_quantile($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_quantile_f32`. */
    public static function normalQuantileF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_normal_quantile_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_quantile_upper`. */
    public static function normalQuantileUpper(float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_normal_quantile_upper($q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_normal_quantile_upper_f32`. */
    public static function normalQuantileUpperF32(float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_normal_quantile_upper_f32($q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_normal_quantile`. */
    public static function lnNormalQuantile(float $lnP): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_normal_quantile($lnP, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_normal_quantile_f32`. */
    public static function lnNormalQuantileF32(float $lnP): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_normal_quantile_f32($lnP, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial`. */
    public static function binomial(float $n, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_binomial($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial_f32`. */
    public static function binomialF32(float $n, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_binomial_f32($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_binomial`. */
    public static function lnBinomial(float $n, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_binomial($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_binomial_f32`. */
    public static function lnBinomialF32(float $n, float $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_binomial_f32($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_pochhammer`. */
    public static function lnPochhammer(float $x, float $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_pochhammer($x, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_pochhammer_f32`. */
    public static function lnPochhammerF32(float $x, float $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_pochhammer_f32($x, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc_c`. */
    public static function betaIncC(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_beta_inc_c($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_beta_inc_c_f32`. */
    public static function betaIncCF32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_beta_inc_c_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_cdf`. */
    public static function studentTCdf(float $df, float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_student_t_cdf($df, $t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_student_t_cdf_f32`. */
    public static function studentTCdfF32(float $df, float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_student_t_cdf_f32($df, $t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_cdf`. */
    public static function fCdf(float $d1, float $d2, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_f_cdf($d1, $d2, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_cdf_f32`. */
    public static function fCdfF32(float $d1, float $d2, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_f_cdf_f32($d1, $d2, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_sf`. */
    public static function fSf(float $d1, float $d2, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_f_sf($d1, $d2, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_f_sf_f32`. */
    public static function fSfF32(float $d1, float $d2, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_f_sf_f32($d1, $d2, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial_cdf`. */
    public static function binomialCdf(float $k, float $n, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_binomial_cdf($k, $n, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_binomial_cdf_f32`. */
    public static function binomialCdfF32(float $k, float $n, float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_binomial_cdf_f32($k, $n, $p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_en`. */
    public static function expintEn(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expint_en($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_en_f32`. */
    public static function expintEnF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expint_en_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_e1`. */
    public static function expintE1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expint_e1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_e1_f32`. */
    public static function expintE1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expint_e1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_polygamma`. */
    public static function polygamma(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_polygamma($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_polygamma_f32`. */
    public static function polygammaF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_polygamma_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hurwitz_zeta`. */
    public static function hurwitzZeta(float $s, float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hurwitz_zeta($s, $q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hurwitz_zeta_f32`. */
    public static function hurwitzZetaF32(float $s, float $q): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hurwitz_zeta_f32($s, $q, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zeta`. */
    public static function zeta(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_zeta($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zeta_f32`. */
    public static function zetaF32(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_zeta_f32($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zetac`. */
    public static function zetac(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_zetac($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zetac_f32`. */
    public static function zetacF32(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_zetac_f32($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dilog`. */
    public static function dilog(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_dilog($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dilog_f32`. */
    public static function dilogF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_dilog_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_eta`. */
    public static function dirichletEta(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_dirichlet_eta($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_eta_f32`. */
    public static function dirichletEtaF32(float $s): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_dirichlet_eta_f32($s, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_h0`. */
    public static function struveH0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_struve_h0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_h0_f32`. */
    public static function struveH0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_struve_h0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_h1`. */
    public static function struveH1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_struve_h1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_h1_f32`. */
    public static function struveH1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_struve_h1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_l0`. */
    public static function struveL0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_struve_l0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_l0_f32`. */
    public static function struveL0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_struve_l0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_l1`. */
    public static function struveL1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_struve_l1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_struve_l1_f32`. */
    public static function struveL1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_struve_l1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j0`. */
    public static function besselJ0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_j0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j0_f32`. */
    public static function besselJ0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_j0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j1`. */
    public static function besselJ1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_j1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j1_f32`. */
    public static function besselJ1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_j1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y0`. */
    public static function besselY0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_y0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y0_f32`. */
    public static function besselY0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_y0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y1`. */
    public static function besselY1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_y1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y1_f32`. */
    public static function besselY1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_y1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i0`. */
    public static function besselI0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i0_f32`. */
    public static function besselI0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i1`. */
    public static function besselI1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i1_f32`. */
    public static function besselI1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i0e`. */
    public static function besselI0e(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i0e($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i0e_f32`. */
    public static function besselI0eF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i0e_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i1e`. */
    public static function besselI1e(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i1e($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i1e_f32`. */
    public static function besselI1eF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i1e_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k0`. */
    public static function besselK0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k0_f32`. */
    public static function besselK0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k1`. */
    public static function besselK1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k1_f32`. */
    public static function besselK1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k0e`. */
    public static function besselK0e(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k0e($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k0e_f32`. */
    public static function besselK0eF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k0e_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k1e`. */
    public static function besselK1e(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k1e($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k1e_f32`. */
    public static function besselK1eF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k1e_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_ai`. */
    public static function airyAi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_ai($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_ai_f32`. */
    public static function airyAiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_ai_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aip`. */
    public static function airyAip(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_aip($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aip_f32`. */
    public static function airyAipF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_aip_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bi`. */
    public static function airyBi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_bi($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bi_f32`. */
    public static function airyBiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_bi_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bip`. */
    public static function airyBip(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_bip($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bip_f32`. */
    public static function airyBipF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_bip_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aie`. */
    public static function airyAie(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_aie($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aie_f32`. */
    public static function airyAieF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_aie_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aipe`. */
    public static function airyAipe(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_aipe($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_aipe_f32`. */
    public static function airyAipeF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_aipe_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bie`. */
    public static function airyBie(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_bie($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bie_f32`. */
    public static function airyBieF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_bie_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bipe`. */
    public static function airyBipe(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_bipe($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_bipe_f32`. */
    public static function airyBipeF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_bipe_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_jn`. */
    public static function besselJn(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_jn($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_jn_f32`. */
    public static function besselJnF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_jn_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_yn`. */
    public static function besselYn(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_yn($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_yn_f32`. */
    public static function besselYnF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_yn_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_in`. */
    public static function besselIn(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_in($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_in_f32`. */
    public static function besselInF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_in_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_ine`. */
    public static function besselIne(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_ine($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_ine_f32`. */
    public static function besselIneF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_ine_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_kn`. */
    public static function besselKn(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_kn($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_kn_f32`. */
    public static function besselKnF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_kn_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_kne`. */
    public static function besselKne(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_kne($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_kne_f32`. */
    public static function besselKneF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_kne_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_spherical_bessel_j`. */
    public static function sphericalBesselJ(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_spherical_bessel_j($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_spherical_bessel_j_f32`. */
    public static function sphericalBesselJF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_spherical_bessel_j_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_spherical_bessel_y`. */
    public static function sphericalBesselY(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_spherical_bessel_y($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_spherical_bessel_y_f32`. */
    public static function sphericalBesselYF32(int $n, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_spherical_bessel_y_f32($n, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_fill`. */
    public static function besselJFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_j_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_j_fill_f32`. */
    public static function besselJFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_j_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_y_fill`. */
    public static function besselYFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_y_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_y_fill_f32`. */
    public static function besselYFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_y_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_i_fill`. */
    public static function besselIFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_i_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_i_fill_f32`. */
    public static function besselIFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_i_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_ie_fill`. */
    public static function besselIeFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_ie_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_ie_fill_f32`. */
    public static function besselIeFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_ie_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_k_fill`. */
    public static function besselKFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_k_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_k_fill_f32`. */
    public static function besselKFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_k_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_ke_fill`. */
    public static function besselKeFill(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_ke_fill($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_ke_fill_f32`. */
    public static function besselKeFillF32(float $x, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_ke_fill_f32($x, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy`. */
    public static function airy(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_f32`. */
    public static function airyF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_scaled`. */
    public static function airyScaled(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_airy_scaled($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_scaled_f32`. */
    public static function airyScaledF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_airy_scaled_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_airy_ai_zeros`. */
    public static function airyAiZeros(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_ai_zeros($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_ai_zeros_f32`. */
    public static function airyAiZerosF32(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_ai_zeros_f32($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_aip_zeros`. */
    public static function airyAipZeros(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_aip_zeros($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_aip_zeros_f32`. */
    public static function airyAipZerosF32(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_aip_zeros_f32($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_bi_zeros`. */
    public static function airyBiZeros(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_bi_zeros($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_bi_zeros_f32`. */
    public static function airyBiZerosF32(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_bi_zeros_f32($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_bip_zeros`. */
    public static function airyBipZeros(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_bip_zeros($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_airy_bip_zeros_f32`. */
    public static function airyBipZerosF32(int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_airy_bip_zeros_f32($outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_hyp1f1`. */
    public static function hyp1f1(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hyp1f1($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp1f1_f32`. */
    public static function hyp1f1F32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hyp1f1_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp1f1_regularized`. */
    public static function hyp1f1Regularized(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hyp1f1_regularized($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp1f1_regularized_f32`. */
    public static function hyp1f1RegularizedF32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hyp1f1_regularized_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyperu`. */
    public static function hyperu(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hyperu($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyperu_f32`. */
    public static function hyperuF32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hyperu_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_hyp1f1`. */
    public static function lnHyp1f1(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_ln_hyp1f1($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_ln_hyp1f1_f32`. */
    public static function lnHyp1f1F32(float $a, float $b, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_ln_hyp1f1_f32($a, $b, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp2f1`. */
    public static function hyp2f1(float $a, float $b, float $c, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hyp2f1($a, $b, $c, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp2f1_f32`. */
    public static function hyp2f1F32(float $a, float $b, float $c, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hyp2f1_f32($a, $b, $c, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp2f1_regularized`. */
    public static function hyp2f1Regularized(float $a, float $b, float $c, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hyp2f1_regularized($a, $b, $c, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hyp2f1_regularized_f32`. */
    public static function hyp2f1RegularizedF32(float $a, float $b, float $c, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hyp2f1_regularized_f32($a, $b, $c, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_polylog`. */
    public static function polylog(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_polylog($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_polylog_f32`. */
    public static function polylogF32(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_polylog_f32($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac`. */
    public static function fermiDirac(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fermi_dirac($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_f32`. */
    public static function fermiDiracF32(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fermi_dirac_f32($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_minus_half`. */
    public static function fermiDiracMinusHalf(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fermi_dirac_minus_half($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_minus_half_f32`. */
    public static function fermiDiracMinusHalfF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fermi_dirac_minus_half_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_half`. */
    public static function fermiDiracHalf(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fermi_dirac_half($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_half_f32`. */
    public static function fermiDiracHalfF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fermi_dirac_half_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_three_halves`. */
    public static function fermiDiracThreeHalves(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fermi_dirac_three_halves($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fermi_dirac_three_halves_f32`. */
    public static function fermiDiracThreeHalvesF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fermi_dirac_three_halves_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bose_einstein`. */
    public static function boseEinstein(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bose_einstein($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bose_einstein_f32`. */
    public static function boseEinsteinF32(float $s, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bose_einstein_f32($s, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0`. */
    public static function lambertW0(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_w0($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_f32`. */
    public static function lambertW0F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_w0_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1`. */
    public static function lambertWm1(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_wm1($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_f32`. */
    public static function lambertWm1F32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_wm1_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_wright_omega`. */
    public static function wrightOmega(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_wright_omega($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_wright_omega_f32`. */
    public static function wrightOmegaF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_wright_omega_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_prime`. */
    public static function lambertW0Prime(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_w0_prime($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_prime_f32`. */
    public static function lambertW0PrimeF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_w0_prime_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_prime`. */
    public static function lambertWm1Prime(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_wm1_prime($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_prime_f32`. */
    public static function lambertWm1PrimeF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_wm1_prime_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_wright_omega_prime`. */
    public static function wrightOmegaPrime(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_wright_omega_prime($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_wright_omega_prime_f32`. */
    public static function wrightOmegaPrimeF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_wright_omega_prime_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_branch`. */
    public static function lambertW0Branch(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_w0_branch($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_branch_f32`. */
    public static function lambertW0BranchF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_w0_branch_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_branch`. */
    public static function lambertWm1Branch(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_wm1_branch($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_branch_f32`. */
    public static function lambertWm1BranchF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_wm1_branch_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_prime_branch`. */
    public static function lambertW0PrimeBranch(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_w0_prime_branch($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_w0_prime_branch_f32`. */
    public static function lambertW0PrimeBranchF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_w0_prime_branch_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_prime_branch`. */
    public static function lambertWm1PrimeBranch(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_lambert_wm1_prime_branch($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_lambert_wm1_prime_branch_f32`. */
    public static function lambertWm1PrimeBranchF32(float $p): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_lambert_wm1_prime_branch_f32($p, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_faddeeva_w`. */
    public static function faddeevaW(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_faddeeva_w($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_faddeeva_w_f32`. */
    public static function faddeevaWF32(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_faddeeva_w_f32($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf_complex`. */
    public static function erfComplex(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erf_complex($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erf_complex_f32`. */
    public static function erfComplexF32(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erf_complex_f32($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc_complex`. */
    public static function erfcComplex(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfc_complex($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfc_complex_f32`. */
    public static function erfcComplexF32(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfc_complex_f32($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfi_complex`. */
    public static function erfiComplex(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_erfi_complex($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_erfi_complex_f32`. */
    public static function erfiComplexF32(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_erfi_complex_f32($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile`. */
    public static function voigtProfile(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_voigt_profile($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_f32`. */
    public static function voigtProfileF32(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_voigt_profile_f32($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dx`. */
    public static function voigtProfileDx(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_voigt_profile_dx($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dx_f32`. */
    public static function voigtProfileDxF32(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_voigt_profile_dx_f32($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dsigma`. */
    public static function voigtProfileDsigma(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_voigt_profile_dsigma($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dsigma_f32`. */
    public static function voigtProfileDsigmaF32(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_voigt_profile_dsigma_f32($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dgamma`. */
    public static function voigtProfileDgamma(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_voigt_profile_dgamma($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_voigt_profile_dgamma_f32`. */
    public static function voigtProfileDgammaF32(float $x, float $sigma, float $gamma): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_voigt_profile_dgamma_f32($x, $sigma, $gamma, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_c`. */
    public static function fresnelC(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fresnel_c($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_c_f32`. */
    public static function fresnelCF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fresnel_c_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_s`. */
    public static function fresnelS(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fresnel_s($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_s_f32`. */
    public static function fresnelSF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fresnel_s_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_f`. */
    public static function fresnelF(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fresnel_f($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_f_f32`. */
    public static function fresnelFF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fresnel_f_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_g`. */
    public static function fresnelG(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fresnel_g($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel_g_f32`. */
    public static function fresnelGF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fresnel_g_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sin_integral`. */
    public static function sinIntegral(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sin_integral($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sin_integral_f32`. */
    public static function sinIntegralF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sin_integral_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sin_integral_si`. */
    public static function sinIntegralSi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sin_integral_si($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sin_integral_si_f32`. */
    public static function sinIntegralSiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sin_integral_si_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cos_integral`. */
    public static function cosIntegral(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_cos_integral($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cos_integral_f32`. */
    public static function cosIntegralF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_cos_integral_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cos_integral_cin`. */
    public static function cosIntegralCin(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_cos_integral_cin($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cos_integral_cin_f32`. */
    public static function cosIntegralCinF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_cos_integral_cin_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinh_integral`. */
    public static function sinhIntegral(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sinh_integral($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_sinh_integral_f32`. */
    public static function sinhIntegralF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sinh_integral_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cosh_integral`. */
    public static function coshIntegral(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_cosh_integral($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_cosh_integral_f32`. */
    public static function coshIntegralF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_cosh_integral_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trig_integral_f`. */
    public static function trigIntegralF(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_trig_integral_f($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trig_integral_f_f32`. */
    public static function trigIntegralFF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_trig_integral_f_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trig_integral_g`. */
    public static function trigIntegralG(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_trig_integral_g($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_trig_integral_g_f32`. */
    public static function trigIntegralGF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_trig_integral_g_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ein`. */
    public static function expintEin(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expint_ein($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ein_f32`. */
    public static function expintEinF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expint_ein_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ei`. */
    public static function expintEi(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expint_ei($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ei_f32`. */
    public static function expintEiF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expint_ei_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ei_scaled`. */
    public static function expintEiScaled(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_expint_ei_scaled($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_expint_ei_scaled_f32`. */
    public static function expintEiScaledF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_expint_ei_scaled_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_integral`. */
    public static function logIntegral(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log_integral($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_integral_f32`. */
    public static function logIntegralF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log_integral_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_integral_offset`. */
    public static function logIntegralOffset(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_log_integral_offset($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_log_integral_offset_f32`. */
    public static function logIntegralOffsetF32(float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_log_integral_offset_f32($x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_fresnel`. */
    public static function fresnel(float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('double[1]');
        $outBC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_fresnel($x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_fresnel_f32`. */
    public static function fresnelF32(float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('float[1]');
        $outBC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_fresnel_f32($x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_sin_cos_integral`. */
    public static function sinCosIntegral(float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('double[1]');
        $outBC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_sin_cos_integral($x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_sin_cos_integral_f32`. */
    public static function sinCosIntegralF32(float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('float[1]');
        $outBC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_sin_cos_integral_f32($x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_zeta_complex`. */
    public static function zetaComplex(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_zeta_complex($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zeta_complex_f32`. */
    public static function zetaComplexF32(float $re, float $im): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_zeta_complex_f32($re, $im, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hurwitz_zeta_complex`. */
    public static function hurwitzZetaComplex(float $re, float $im, float $a): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hurwitz_zeta_complex($re, $im, $a, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hurwitz_zeta_complex_f32`. */
    public static function hurwitzZetaComplexF32(float $re, float $im, float $a): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hurwitz_zeta_complex_f32($re, $im, $a, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_riemann_siegel_theta`. */
    public static function riemannSiegelTheta(float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_riemann_siegel_theta($t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_riemann_siegel_theta_f32`. */
    public static function riemannSiegelThetaF32(float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_riemann_siegel_theta_f32($t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hardy_z`. */
    public static function hardyZ(float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_hardy_z($t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_hardy_z_f32`. */
    public static function hardyZF32(float $t): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_hardy_z_f32($t, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gram_point`. */
    public static function gramPoint(int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_gram_point($n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_gram_point_f32`. */
    public static function gramPointF32(int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_gram_point_f32($n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zeta_zero`. */
    public static function zetaZero(int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_zeta_zero($n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_zeta_zero_f32`. */
    public static function zetaZeroF32(int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_zeta_zero_f32($n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_stieltjes_gamma`. */
    public static function stieltjesGamma(int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_stieltjes_gamma($k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_stieltjes_gamma_f32`. */
    public static function stieltjesGammaF32(int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_stieltjes_gamma_f32($k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_l`. */
    public static function dirichletL(float $re, float $im, int $q, int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_dirichlet_l($re, $im, $q, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_l_f32`. */
    public static function dirichletLF32(float $re, float $im, int $q, int $n): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_dirichlet_l_f32($re, $im, $q, $n, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_character_value`. */
    public static function dirichletCharacterValue(int $q, int $n, int $m): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_dirichlet_character_value($q, $n, $m, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_character_value_f32`. */
    public static function dirichletCharacterValueF32(int $q, int $n, int $m): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_dirichlet_character_value_f32($q, $n, $m, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_dirichlet_character_info`. */
    public static function dirichletCharacterInfo(int $q, int $n): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $propsC = $_ffi->new('uint32_t[4]');
        $_code = $_ffi->rm_special_dirichlet_character_info($q, $n, $propsC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($propsC, 4);
    }

    /** Call `rm_special_bessel_j_nu`. */
    public static function besselJNu(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_j_nu($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_nu_f32`. */
    public static function besselJNuF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_j_nu_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y_nu`. */
    public static function besselYNu(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_y_nu($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y_nu_f32`. */
    public static function besselYNuF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_y_nu_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i_nu`. */
    public static function besselINu(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i_nu($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i_nu_f32`. */
    public static function besselINuF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i_nu_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k_nu`. */
    public static function besselKNu(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k_nu($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k_nu_f32`. */
    public static function besselKNuF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k_nu_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i_nu_scaled`. */
    public static function besselINuScaled(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_i_nu_scaled($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_i_nu_scaled_f32`. */
    public static function besselINuScaledF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_i_nu_scaled_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k_nu_scaled`. */
    public static function besselKNuScaled(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_k_nu_scaled($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_k_nu_scaled_f32`. */
    public static function besselKNuScaledF32(float $nu, float $x): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_k_nu_scaled_f32($nu, $x, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_jy_nu`. */
    public static function besselJyNu(float $nu, float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('double[1]');
        $outBC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_jy_nu($nu, $x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_bessel_jy_nu_f32`. */
    public static function besselJyNuF32(float $nu, float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('float[1]');
        $outBC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_jy_nu_f32($nu, $x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_bessel_ik_nu`. */
    public static function besselIkNu(float $nu, float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('double[1]');
        $outBC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_ik_nu($nu, $x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_bessel_ik_nu_f32`. */
    public static function besselIkNuF32(float $nu, float $x): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outAC = $_ffi->new('float[1]');
        $outBC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_ik_nu_f32($nu, $x, $outAC, $outBC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return [$outAC[0], $outBC[0]];
    }

    /** Call `rm_special_bessel_j_zero`. */
    public static function besselJZero(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_j_zero($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_zero_f32`. */
    public static function besselJZeroF32(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_j_zero_f32($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y_zero`. */
    public static function besselYZero(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_y_zero($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_y_zero_f32`. */
    public static function besselYZeroF32(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_y_zero_f32($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_prime_zero`. */
    public static function besselJPrimeZero(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[1]');
        $_code = $_ffi->rm_special_bessel_j_prime_zero($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_prime_zero_f32`. */
    public static function besselJPrimeZeroF32(int $n, int $k): float
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[1]');
        $_code = $_ffi->rm_special_bessel_j_prime_zero_f32($n, $k, $outC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return $outC[0];
    }

    /** Call `rm_special_bessel_j_zeros`. */
    public static function besselJZeros(int $n, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('double[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_j_zeros($n, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_bessel_j_zeros_f32`. */
    public static function besselJZerosF32(int $n, int $len): array
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $outC = $_ffi->new('float[' . max($len, 1) . ']');
        $_code = $_ffi->rm_special_bessel_j_zeros_f32($n, $outC, $len, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::list($outC, $len);
    }

    /** Call `rm_special_gamma_propagate`. */
    public static function gammaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_propagate_f32`. */
    public static function gammaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_gamma_propagate`. */
    public static function lnGammaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_gamma_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_gamma_propagate_f32`. */
    public static function lnGammaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_gamma_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_digamma_propagate`. */
    public static function digammaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_digamma_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_digamma_propagate_f32`. */
    public static function digammaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_digamma_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_trigamma_propagate`. */
    public static function trigammaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_trigamma_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_trigamma_propagate_f32`. */
    public static function trigammaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_trigamma_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erf_propagate`. */
    public static function erfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erf_propagate_f32`. */
    public static function erfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfc_propagate`. */
    public static function erfcPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfc_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfc_propagate_f32`. */
    public static function erfcPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfc_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfcx_propagate`. */
    public static function erfcxPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfcx_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfcx_propagate_f32`. */
    public static function erfcxPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfcx_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dawson_propagate`. */
    public static function dawsonPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dawson_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dawson_propagate_f32`. */
    public static function dawsonPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dawson_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erf_inv_propagate`. */
    public static function erfInvPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erf_inv_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erf_inv_propagate_f32`. */
    public static function erfInvPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erf_inv_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfc_inv_propagate`. */
    public static function erfcInvPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfc_inv_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfc_inv_propagate_f32`. */
    public static function erfcInvPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfc_inv_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_propagate`. */
    public static function betaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_propagate_f32`. */
    public static function betaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_beta_propagate`. */
    public static function lnBetaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_beta_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_beta_propagate_f32`. */
    public static function lnBetaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_beta_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_ratio_propagate`. */
    public static function gammaRatioPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_ratio_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_ratio_propagate_f32`. */
    public static function gammaRatioPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_ratio_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_pochhammer_propagate`. */
    public static function pochhammerPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_pochhammer_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_pochhammer_propagate_f32`. */
    public static function pochhammerPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_pochhammer_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_p_propagate`. */
    public static function gammaPPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_p_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_p_propagate_f32`. */
    public static function gammaPPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_p_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_q_propagate`. */
    public static function gammaQPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_q_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_q_propagate_f32`. */
    public static function gammaQPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_q_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_p_inv_propagate`. */
    public static function gammaPInvPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_p_inv_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_p_inv_propagate_f32`. */
    public static function gammaPInvPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_p_inv_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_q_inv_propagate`. */
    public static function gammaQInvPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_q_inv_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_gamma_q_inv_propagate_f32`. */
    public static function gammaQInvPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_gamma_q_inv_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_propagate`. */
    public static function betaIncPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_propagate_f32`. */
    public static function betaIncPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_inv_propagate`. */
    public static function betaIncInvPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_inv_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_inv_propagate_f32`. */
    public static function betaIncInvPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_inv_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfi_propagate`. */
    public static function erfiPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfi_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_erfi_propagate_f32`. */
    public static function erfiPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_erfi_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_erfc_propagate`. */
    public static function lnErfcPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_erfc_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_erfc_propagate_f32`. */
    public static function lnErfcPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_erfc_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_cdf_propagate`. */
    public static function normalCdfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_cdf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_cdf_propagate_f32`. */
    public static function normalCdfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_cdf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_normal_cdf_propagate`. */
    public static function lnNormalCdfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_normal_cdf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_normal_cdf_propagate_f32`. */
    public static function lnNormalCdfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_normal_cdf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_quantile_propagate`. */
    public static function normalQuantilePropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_quantile_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_quantile_propagate_f32`. */
    public static function normalQuantilePropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_quantile_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_quantile_upper_propagate`. */
    public static function normalQuantileUpperPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_quantile_upper_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_normal_quantile_upper_propagate_f32`. */
    public static function normalQuantileUpperPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_normal_quantile_upper_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_normal_quantile_propagate`. */
    public static function lnNormalQuantilePropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_normal_quantile_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_normal_quantile_propagate_f32`. */
    public static function lnNormalQuantilePropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_normal_quantile_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_binomial_propagate`. */
    public static function binomialPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_binomial_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_binomial_propagate_f32`. */
    public static function binomialPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_binomial_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_binomial_propagate`. */
    public static function lnBinomialPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_binomial_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_binomial_propagate_f32`. */
    public static function lnBinomialPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_binomial_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_pochhammer_propagate`. */
    public static function lnPochhammerPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_pochhammer_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_ln_pochhammer_propagate_f32`. */
    public static function lnPochhammerPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_ln_pochhammer_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_c_propagate`. */
    public static function betaIncCPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_c_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_beta_inc_c_propagate_f32`. */
    public static function betaIncCPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_beta_inc_c_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_student_t_cdf_propagate`. */
    public static function studentTCdfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_student_t_cdf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_student_t_cdf_propagate_f32`. */
    public static function studentTCdfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_student_t_cdf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_f_cdf_propagate`. */
    public static function fCdfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_f_cdf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_f_cdf_propagate_f32`. */
    public static function fCdfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_f_cdf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_f_sf_propagate`. */
    public static function fSfPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_f_sf_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_f_sf_propagate_f32`. */
    public static function fSfPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_f_sf_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_e1_propagate`. */
    public static function expintE1Propagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_e1_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_e1_propagate_f32`. */
    public static function expintE1PropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_e1_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_hurwitz_zeta_propagate`. */
    public static function hurwitzZetaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_hurwitz_zeta_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_hurwitz_zeta_propagate_f32`. */
    public static function hurwitzZetaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_hurwitz_zeta_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_zeta_propagate`. */
    public static function zetaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_zeta_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_zeta_propagate_f32`. */
    public static function zetaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_zeta_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_zetac_propagate`. */
    public static function zetacPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_zetac_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_zetac_propagate_f32`. */
    public static function zetacPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_zetac_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dilog_propagate`. */
    public static function dilogPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dilog_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dilog_propagate_f32`. */
    public static function dilogPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dilog_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dirichlet_eta_propagate`. */
    public static function dirichletEtaPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dirichlet_eta_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_dirichlet_eta_propagate_f32`. */
    public static function dirichletEtaPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_dirichlet_eta_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_h0_propagate`. */
    public static function struveH0Propagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_h0_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_h0_propagate_f32`. */
    public static function struveH0PropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_h0_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_h1_propagate`. */
    public static function struveH1Propagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_h1_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_h1_propagate_f32`. */
    public static function struveH1PropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_h1_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_l0_propagate`. */
    public static function struveL0Propagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_l0_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_l0_propagate_f32`. */
    public static function struveL0PropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_l0_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_l1_propagate`. */
    public static function struveL1Propagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_l1_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_struve_l1_propagate_f32`. */
    public static function struveL1PropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_struve_l1_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sin_integral_propagate`. */
    public static function sinIntegralPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sin_integral_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sin_integral_propagate_f32`. */
    public static function sinIntegralPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sin_integral_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_cos_integral_propagate`. */
    public static function cosIntegralPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_cos_integral_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_cos_integral_propagate_f32`. */
    public static function cosIntegralPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_cos_integral_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sinh_integral_propagate`. */
    public static function sinhIntegralPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sinh_integral_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sinh_integral_propagate_f32`. */
    public static function sinhIntegralPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sinh_integral_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_cosh_integral_propagate`. */
    public static function coshIntegralPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_cosh_integral_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_cosh_integral_propagate_f32`. */
    public static function coshIntegralPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_cosh_integral_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ein_propagate`. */
    public static function expintEinPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ein_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ein_propagate_f32`. */
    public static function expintEinPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ein_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ei_propagate`. */
    public static function expintEiPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ei_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ei_propagate_f32`. */
    public static function expintEiPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ei_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ei_scaled_propagate`. */
    public static function expintEiScaledPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ei_scaled_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_ei_scaled_propagate_f32`. */
    public static function expintEiScaledPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_ei_scaled_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log_integral_propagate`. */
    public static function logIntegralPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log_integral_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log_integral_propagate_f32`. */
    public static function logIntegralPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log_integral_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log_integral_offset_propagate`. */
    public static function logIntegralOffsetPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log_integral_offset_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log_integral_offset_propagate_f32`. */
    public static function logIntegralOffsetPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log_integral_offset_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fresnel_c_propagate`. */
    public static function fresnelCPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fresnel_c_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fresnel_c_propagate_f32`. */
    public static function fresnelCPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fresnel_c_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fresnel_s_propagate`. */
    public static function fresnelSPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fresnel_s_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fresnel_s_propagate_f32`. */
    public static function fresnelSPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fresnel_s_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log1pexp_propagate`. */
    public static function log1pexpPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log1pexp_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_log1pexp_propagate_f32`. */
    public static function log1pexpPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_log1pexp_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_logit_propagate`. */
    public static function logitPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_logit_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_logit_propagate_f32`. */
    public static function logitPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_logit_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expit_propagate`. */
    public static function expitPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expit_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expit_propagate_f32`. */
    public static function expitPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expit_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sinc_propagate`. */
    public static function sincPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sinc_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_sinc_propagate_f32`. */
    public static function sincPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_sinc_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_exprel_propagate`. */
    public static function exprelPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_exprel_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_exprel_propagate_f32`. */
    public static function exprelPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_exprel_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_xlogy_propagate`. */
    public static function xlogyPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_xlogy_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_xlogy_propagate_f32`. */
    public static function xlogyPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_xlogy_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_polylog_propagate`. */
    public static function polylogPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_polylog_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_polylog_propagate_f32`. */
    public static function polylogPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_polylog_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fermi_dirac_propagate`. */
    public static function fermiDiracPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fermi_dirac_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_fermi_dirac_propagate_f32`. */
    public static function fermiDiracPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_fermi_dirac_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_bose_einstein_propagate`. */
    public static function boseEinsteinPropagate(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_bose_einstein_propagate($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_bose_einstein_propagate_f32`. */
    public static function boseEinsteinPropagateF32(array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_bose_einstein_propagate_f32($inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_binomial_cdf_propagate`. */
    public static function binomialCdfPropagate(float $k, float $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_binomial_cdf_propagate($k, $n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_binomial_cdf_propagate_f32`. */
    public static function binomialCdfPropagateF32(float $k, float $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_binomial_cdf_propagate_f32($k, $n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_en_propagate`. */
    public static function expintEnPropagate(int $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_en_propagate($n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_expint_en_propagate_f32`. */
    public static function expintEnPropagateF32(int $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_expint_en_propagate_f32($n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_polygamma_propagate`. */
    public static function polygammaPropagate(int $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured');
        $correlationC = Native::numbers($_ffi, 'double', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out');
        $gradientC = $_ffi->new('double[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_polygamma_propagate($n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_polygamma_propagate_f32`. */
    public static function polygammaPropagateF32(int $n, array $in, ?array $correlation = null): PropagateResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $_count = count($in);
        $inC = Native::measuredArray($_ffi, $in, 'rm_measured_f32');
        $correlationC = Native::numbers($_ffi, 'float', $correlation, $_count * $_count);
        $outC = $_ffi->new('rm_measured_out_f32');
        $gradientC = $_ffi->new('float[' . max($_count, 1) . ']');
        $_code = $_ffi->rm_special_polygamma_propagate_f32($n, $inC, $correlationC, FFI::addr($outC), $gradientC, FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::propagate($outC, $gradientC, $_count);
    }

    /** Call `rm_special_bessel_j_nu_u`. */
    public static function besselJNuU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_j_nu_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_j_nu_u_f32`. */
    public static function besselJNuUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_j_nu_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_y_nu_u`. */
    public static function besselYNuU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_y_nu_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_y_nu_u_f32`. */
    public static function besselYNuUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_y_nu_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_i_nu_u`. */
    public static function besselINuU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_i_nu_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_i_nu_u_f32`. */
    public static function besselINuUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_i_nu_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_k_nu_u`. */
    public static function besselKNuU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_k_nu_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_k_nu_u_f32`. */
    public static function besselKNuUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_k_nu_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_i_nu_scaled_u`. */
    public static function besselINuScaledU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_i_nu_scaled_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_i_nu_scaled_u_f32`. */
    public static function besselINuScaledUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_i_nu_scaled_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_k_nu_scaled_u`. */
    public static function besselKNuScaledU(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bessel_k_nu_scaled_u($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bessel_k_nu_scaled_u_f32`. */
    public static function besselKNuScaledUF32(Measured $nu, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nuC = Native::measured($_ffi, $nu, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bessel_k_nu_scaled_u_f32($nuC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_u`. */
    public static function gammaU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_u_f32`. */
    public static function gammaUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_gamma_u`. */
    public static function lnGammaU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_gamma_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_gamma_u_f32`. */
    public static function lnGammaUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_gamma_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_digamma_u`. */
    public static function digammaU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_digamma_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_digamma_u_f32`. */
    public static function digammaUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_digamma_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_trigamma_u`. */
    public static function trigammaU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_trigamma_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_trigamma_u_f32`. */
    public static function trigammaUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_trigamma_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erf_u`. */
    public static function erfU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erf_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erf_u_f32`. */
    public static function erfUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erf_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfc_u`. */
    public static function erfcU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erfc_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfc_u_f32`. */
    public static function erfcUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erfc_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfcx_u`. */
    public static function erfcxU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erfcx_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfcx_u_f32`. */
    public static function erfcxUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erfcx_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dawson_u`. */
    public static function dawsonU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_dawson_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dawson_u_f32`. */
    public static function dawsonUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_dawson_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erf_inv_u`. */
    public static function erfInvU(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erf_inv_u($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erf_inv_u_f32`. */
    public static function erfInvUF32(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erf_inv_u_f32($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfc_inv_u`. */
    public static function erfcInvU(Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $qC = Native::measured($_ffi, $q, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erfc_inv_u($qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfc_inv_u_f32`. */
    public static function erfcInvUF32(Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $qC = Native::measured($_ffi, $q, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erfc_inv_u_f32($qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_u`. */
    public static function betaU(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_beta_u($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_u_f32`. */
    public static function betaUF32(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_beta_u_f32($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_beta_u`. */
    public static function lnBetaU(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_beta_u($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_beta_u_f32`. */
    public static function lnBetaUF32(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_beta_u_f32($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_ratio_u`. */
    public static function gammaRatioU(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_ratio_u($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_ratio_u_f32`. */
    public static function gammaRatioUF32(Measured $a, Measured $b): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_ratio_u_f32($aC, $bC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_pochhammer_u`. */
    public static function pochhammerU(Measured $x, Measured $n): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $nC = Native::measured($_ffi, $n, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_pochhammer_u($xC, $nC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_pochhammer_u_f32`. */
    public static function pochhammerUF32(Measured $x, Measured $n): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $nC = Native::measured($_ffi, $n, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_pochhammer_u_f32($xC, $nC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_p_u`. */
    public static function gammaPU(Measured $a, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_p_u($aC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_p_u_f32`. */
    public static function gammaPUF32(Measured $a, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_p_u_f32($aC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_q_u`. */
    public static function gammaQU(Measured $a, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_q_u($aC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_q_u_f32`. */
    public static function gammaQUF32(Measured $a, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_q_u_f32($aC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_p_inv_u`. */
    public static function gammaPInvU(Measured $a, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_p_inv_u($aC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_p_inv_u_f32`. */
    public static function gammaPInvUF32(Measured $a, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_p_inv_u_f32($aC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_q_inv_u`. */
    public static function gammaQInvU(Measured $a, Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $qC = Native::measured($_ffi, $q, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_gamma_q_inv_u($aC, $qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_gamma_q_inv_u_f32`. */
    public static function gammaQInvUF32(Measured $a, Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $qC = Native::measured($_ffi, $q, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_gamma_q_inv_u_f32($aC, $qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_u`. */
    public static function betaIncU(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_beta_inc_u($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_u_f32`. */
    public static function betaIncUF32(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_beta_inc_u_f32($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_inv_u`. */
    public static function betaIncInvU(Measured $a, Measured $b, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_beta_inc_inv_u($aC, $bC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_inv_u_f32`. */
    public static function betaIncInvUF32(Measured $a, Measured $b, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_beta_inc_inv_u_f32($aC, $bC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfi_u`. */
    public static function erfiU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_erfi_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_erfi_u_f32`. */
    public static function erfiUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_erfi_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_erfc_u`. */
    public static function lnErfcU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_erfc_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_erfc_u_f32`. */
    public static function lnErfcUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_erfc_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_cdf_u`. */
    public static function normalCdfU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_normal_cdf_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_cdf_u_f32`. */
    public static function normalCdfUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_normal_cdf_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_normal_cdf_u`. */
    public static function lnNormalCdfU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_normal_cdf_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_normal_cdf_u_f32`. */
    public static function lnNormalCdfUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_normal_cdf_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_quantile_u`. */
    public static function normalQuantileU(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_normal_quantile_u($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_quantile_u_f32`. */
    public static function normalQuantileUF32(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_normal_quantile_u_f32($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_quantile_upper_u`. */
    public static function normalQuantileUpperU(Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $qC = Native::measured($_ffi, $q, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_normal_quantile_upper_u($qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_normal_quantile_upper_u_f32`. */
    public static function normalQuantileUpperUF32(Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $qC = Native::measured($_ffi, $q, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_normal_quantile_upper_u_f32($qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_normal_quantile_u`. */
    public static function lnNormalQuantileU(Measured $lnP): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $lnPC = Native::measured($_ffi, $lnP, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_normal_quantile_u($lnPC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_normal_quantile_u_f32`. */
    public static function lnNormalQuantileUF32(Measured $lnP): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $lnPC = Native::measured($_ffi, $lnP, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_normal_quantile_u_f32($lnPC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_binomial_u`. */
    public static function binomialU(Measured $n, Measured $k): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nC = Native::measured($_ffi, $n, 'rm_measured');
        $kC = Native::measured($_ffi, $k, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_binomial_u($nC, $kC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_binomial_u_f32`. */
    public static function binomialUF32(Measured $n, Measured $k): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nC = Native::measured($_ffi, $n, 'rm_measured_f32');
        $kC = Native::measured($_ffi, $k, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_binomial_u_f32($nC, $kC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_binomial_u`. */
    public static function lnBinomialU(Measured $n, Measured $k): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nC = Native::measured($_ffi, $n, 'rm_measured');
        $kC = Native::measured($_ffi, $k, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_binomial_u($nC, $kC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_binomial_u_f32`. */
    public static function lnBinomialUF32(Measured $n, Measured $k): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $nC = Native::measured($_ffi, $n, 'rm_measured_f32');
        $kC = Native::measured($_ffi, $k, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_binomial_u_f32($nC, $kC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_pochhammer_u`. */
    public static function lnPochhammerU(Measured $x, Measured $n): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $nC = Native::measured($_ffi, $n, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_ln_pochhammer_u($xC, $nC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_ln_pochhammer_u_f32`. */
    public static function lnPochhammerUF32(Measured $x, Measured $n): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $nC = Native::measured($_ffi, $n, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_ln_pochhammer_u_f32($xC, $nC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_c_u`. */
    public static function betaIncCU(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_beta_inc_c_u($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_beta_inc_c_u_f32`. */
    public static function betaIncCUF32(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_beta_inc_c_u_f32($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_student_t_cdf_u`. */
    public static function studentTCdfU(Measured $df, Measured $t): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $dfC = Native::measured($_ffi, $df, 'rm_measured');
        $tC = Native::measured($_ffi, $t, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_student_t_cdf_u($dfC, $tC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_student_t_cdf_u_f32`. */
    public static function studentTCdfUF32(Measured $df, Measured $t): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $dfC = Native::measured($_ffi, $df, 'rm_measured_f32');
        $tC = Native::measured($_ffi, $t, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_student_t_cdf_u_f32($dfC, $tC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_f_cdf_u`. */
    public static function fCdfU(Measured $d1, Measured $d2, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $d1C = Native::measured($_ffi, $d1, 'rm_measured');
        $d2C = Native::measured($_ffi, $d2, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_f_cdf_u($d1C, $d2C, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_f_cdf_u_f32`. */
    public static function fCdfUF32(Measured $d1, Measured $d2, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $d1C = Native::measured($_ffi, $d1, 'rm_measured_f32');
        $d2C = Native::measured($_ffi, $d2, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_f_cdf_u_f32($d1C, $d2C, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_f_sf_u`. */
    public static function fSfU(Measured $d1, Measured $d2, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $d1C = Native::measured($_ffi, $d1, 'rm_measured');
        $d2C = Native::measured($_ffi, $d2, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_f_sf_u($d1C, $d2C, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_f_sf_u_f32`. */
    public static function fSfUF32(Measured $d1, Measured $d2, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $d1C = Native::measured($_ffi, $d1, 'rm_measured_f32');
        $d2C = Native::measured($_ffi, $d2, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_f_sf_u_f32($d1C, $d2C, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_binomial_cdf_u`. */
    public static function binomialCdfU(Measured $k, Measured $n, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $kC = Native::measured($_ffi, $k, 'rm_measured');
        $nC = Native::measured($_ffi, $n, 'rm_measured');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_binomial_cdf_u($kC, $nC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_binomial_cdf_u_f32`. */
    public static function binomialCdfUF32(Measured $k, Measured $n, Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $kC = Native::measured($_ffi, $k, 'rm_measured_f32');
        $nC = Native::measured($_ffi, $n, 'rm_measured_f32');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_binomial_cdf_u_f32($kC, $nC, $pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_en_u`. */
    public static function expintEnU(int $n, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expint_en_u($n, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_en_u_f32`. */
    public static function expintEnUF32(int $n, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expint_en_u_f32($n, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_e1_u`. */
    public static function expintE1U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expint_e1_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_e1_u_f32`. */
    public static function expintE1UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expint_e1_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_polygamma_u`. */
    public static function polygammaU(int $n, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_polygamma_u($n, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_polygamma_u_f32`. */
    public static function polygammaUF32(int $n, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_polygamma_u_f32($n, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hurwitz_zeta_u`. */
    public static function hurwitzZetaU(Measured $s, Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $qC = Native::measured($_ffi, $q, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_hurwitz_zeta_u($sC, $qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hurwitz_zeta_u_f32`. */
    public static function hurwitzZetaUF32(Measured $s, Measured $q): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $qC = Native::measured($_ffi, $q, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_hurwitz_zeta_u_f32($sC, $qC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_zeta_u`. */
    public static function zetaU(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_zeta_u($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_zeta_u_f32`. */
    public static function zetaUF32(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_zeta_u_f32($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_zetac_u`. */
    public static function zetacU(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_zetac_u($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_zetac_u_f32`. */
    public static function zetacUF32(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_zetac_u_f32($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dilog_u`. */
    public static function dilogU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_dilog_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dilog_u_f32`. */
    public static function dilogUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_dilog_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dirichlet_eta_u`. */
    public static function dirichletEtaU(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_dirichlet_eta_u($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_dirichlet_eta_u_f32`. */
    public static function dirichletEtaUF32(Measured $s): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_dirichlet_eta_u_f32($sC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_h0_u`. */
    public static function struveH0U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_struve_h0_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_h0_u_f32`. */
    public static function struveH0UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_struve_h0_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_h1_u`. */
    public static function struveH1U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_struve_h1_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_h1_u_f32`. */
    public static function struveH1UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_struve_h1_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_l0_u`. */
    public static function struveL0U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_struve_l0_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_l0_u_f32`. */
    public static function struveL0UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_struve_l0_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_l1_u`. */
    public static function struveL1U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_struve_l1_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_struve_l1_u_f32`. */
    public static function struveL1UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_struve_l1_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sin_integral_u`. */
    public static function sinIntegralU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_sin_integral_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sin_integral_u_f32`. */
    public static function sinIntegralUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_sin_integral_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_cos_integral_u`. */
    public static function cosIntegralU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_cos_integral_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_cos_integral_u_f32`. */
    public static function cosIntegralUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_cos_integral_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sinh_integral_u`. */
    public static function sinhIntegralU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_sinh_integral_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sinh_integral_u_f32`. */
    public static function sinhIntegralUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_sinh_integral_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_cosh_integral_u`. */
    public static function coshIntegralU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_cosh_integral_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_cosh_integral_u_f32`. */
    public static function coshIntegralUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_cosh_integral_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ein_u`. */
    public static function expintEinU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expint_ein_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ein_u_f32`. */
    public static function expintEinUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expint_ein_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ei_u`. */
    public static function expintEiU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expint_ei_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ei_u_f32`. */
    public static function expintEiUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expint_ei_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ei_scaled_u`. */
    public static function expintEiScaledU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expint_ei_scaled_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expint_ei_scaled_u_f32`. */
    public static function expintEiScaledUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expint_ei_scaled_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log_integral_u`. */
    public static function logIntegralU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_log_integral_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log_integral_u_f32`. */
    public static function logIntegralUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_log_integral_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log_integral_offset_u`. */
    public static function logIntegralOffsetU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_log_integral_offset_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log_integral_offset_u_f32`. */
    public static function logIntegralOffsetUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_log_integral_offset_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fresnel_c_u`. */
    public static function fresnelCU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_fresnel_c_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fresnel_c_u_f32`. */
    public static function fresnelCUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_fresnel_c_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fresnel_s_u`. */
    public static function fresnelSU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_fresnel_s_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fresnel_s_u_f32`. */
    public static function fresnelSUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_fresnel_s_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log1pexp_u`. */
    public static function log1pexpU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_log1pexp_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_log1pexp_u_f32`. */
    public static function log1pexpUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_log1pexp_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_logit_u`. */
    public static function logitU(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_logit_u($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_logit_u_f32`. */
    public static function logitUF32(Measured $p): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $pC = Native::measured($_ffi, $p, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_logit_u_f32($pC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expit_u`. */
    public static function expitU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_expit_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_expit_u_f32`. */
    public static function expitUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_expit_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sinc_u`. */
    public static function sincU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_sinc_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_sinc_u_f32`. */
    public static function sincUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_sinc_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_exprel_u`. */
    public static function exprelU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_exprel_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_exprel_u_f32`. */
    public static function exprelUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_exprel_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_xlogy_u`. */
    public static function xlogyU(Measured $x, Measured $y): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $yC = Native::measured($_ffi, $y, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_xlogy_u($xC, $yC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_xlogy_u_f32`. */
    public static function xlogyUF32(Measured $x, Measured $y): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $yC = Native::measured($_ffi, $y, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_xlogy_u_f32($xC, $yC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_polylog_u`. */
    public static function polylogU(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_polylog_u($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_polylog_u_f32`. */
    public static function polylogUF32(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_polylog_u_f32($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fermi_dirac_u`. */
    public static function fermiDiracU(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_fermi_dirac_u($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_fermi_dirac_u_f32`. */
    public static function fermiDiracUF32(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_fermi_dirac_u_f32($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bose_einstein_u`. */
    public static function boseEinsteinU(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_bose_einstein_u($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_bose_einstein_u_f32`. */
    public static function boseEinsteinUF32(Measured $s, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $sC = Native::measured($_ffi, $s, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_bose_einstein_u_f32($sC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hyp1f1_u`. */
    public static function hyp1f1U(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_hyp1f1_u($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hyp1f1_u_f32`. */
    public static function hyp1f1UF32(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_hyp1f1_u_f32($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hyperu_u`. */
    public static function hyperuU(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured');
        $bC = Native::measured($_ffi, $b, 'rm_measured');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_hyperu_u($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_hyperu_u_f32`. */
    public static function hyperuUF32(Measured $a, Measured $b, Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $aC = Native::measured($_ffi, $a, 'rm_measured_f32');
        $bC = Native::measured($_ffi, $b, 'rm_measured_f32');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_hyperu_u_f32($aC, $bC, $xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_lambert_w0_u`. */
    public static function lambertW0U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_lambert_w0_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_lambert_w0_u_f32`. */
    public static function lambertW0UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_lambert_w0_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_lambert_wm1_u`. */
    public static function lambertWm1U(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_lambert_wm1_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_lambert_wm1_u_f32`. */
    public static function lambertWm1UF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_lambert_wm1_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_wright_omega_u`. */
    public static function wrightOmegaU(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_wright_omega_u($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_wright_omega_u_f32`. */
    public static function wrightOmegaUF32(Measured $x): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_wright_omega_u_f32($xC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_voigt_profile_u`. */
    public static function voigtProfileU(Measured $x, Measured $sigma, Measured $gamma): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured');
        $sigmaC = Native::measured($_ffi, $sigma, 'rm_measured');
        $gammaC = Native::measured($_ffi, $gamma, 'rm_measured');
        $outC = $_ffi->new('rm_measured_out');
        $_code = $_ffi->rm_special_voigt_profile_u($xC, $sigmaC, $gammaC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }

    /** Call `rm_special_voigt_profile_u_f32`. */
    public static function voigtProfileUF32(Measured $x, Measured $sigma, Measured $gamma): MeasuredResult
    {
        $_ffi = Native::ffi();
        $_detail = $_ffi->new('rm_special_error_detail');
        $xC = Native::measured($_ffi, $x, 'rm_measured_f32');
        $sigmaC = Native::measured($_ffi, $sigma, 'rm_measured_f32');
        $gammaC = Native::measured($_ffi, $gamma, 'rm_measured_f32');
        $outC = $_ffi->new('rm_measured_out_f32');
        $_code = $_ffi->rm_special_voigt_profile_u_f32($xC, $sigmaC, $gammaC, FFI::addr($outC), FFI::addr($_detail));
        Native::check($_code, $_detail);
        return Native::result($outC);
    }
}
