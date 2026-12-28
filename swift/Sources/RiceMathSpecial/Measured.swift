// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathSpecial

extension Special {
    public static func besselJNu(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_nu_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselJNu(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_j_nu_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselYNu(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_nu_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselYNu(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_y_nu_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselINu(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselINu(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselKNu(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselKNu(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselINuScaled(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_scaled_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselINuScaled(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_i_nu_scaled_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselKNuScaled(_ nu: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_scaled_u(rm_measured(value: nu.value, std_dev: nu.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func besselKNuScaled(_ nu: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bessel_k_nu_scaled_u_f32(rm_measured_f32(value: nu.value, std_dev: nu.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gamma(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gamma(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnGamma(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_gamma_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnGamma(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_gamma_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func digamma(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_digamma_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func digamma(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_digamma_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func trigamma(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trigamma_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func trigamma(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_trigamma_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erf(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erf(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfc(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfc(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfcx(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfcx_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfcx(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfcx_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dawson(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dawson_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dawson(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dawson_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfInv(_ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_inv_u(rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfInv(_ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erf_inv_u_f32(rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfcInv(_ q: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_inv_u(rm_measured(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfcInv(_ q: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfc_inv_u_f32(rm_measured_f32(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func beta(_ a: Measured, _ b: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func beta(_ a: MeasuredFloat, _ b: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnBeta(_ a: Measured, _ b: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_beta_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnBeta(_ a: MeasuredFloat, _ b: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_beta_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaRatio(_ a: Measured, _ b: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_ratio_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaRatio(_ a: MeasuredFloat, _ b: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_ratio_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func pochhammer(_ x: Measured, _ n: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_pochhammer_u(rm_measured(value: x.value, std_dev: x.stdDev), rm_measured(value: n.value, std_dev: n.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func pochhammer(_ x: MeasuredFloat, _ n: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_pochhammer_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), rm_measured_f32(value: n.value, std_dev: n.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaP(_ a: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaP(_ a: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaQ(_ a: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaQ(_ a: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaPInv(_ a: Measured, _ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_inv_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaPInv(_ a: MeasuredFloat, _ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_p_inv_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaQInv(_ a: Measured, _ q: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_inv_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func gammaQInv(_ a: MeasuredFloat, _ q: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_gamma_q_inv_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaInc(_ a: Measured, _ b: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaInc(_ a: MeasuredFloat, _ b: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaIncInv(_ a: Measured, _ b: Measured, _ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_inv_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaIncInv(_ a: MeasuredFloat, _ b: MeasuredFloat, _ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_inv_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfi(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func erfi(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_erfi_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnErfc(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_erfc_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnErfc(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_erfc_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalCdf(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_cdf_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalCdf(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_cdf_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnNormalCdf(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_cdf_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnNormalCdf(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_cdf_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalQuantile(_ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_u(rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalQuantile(_ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_u_f32(rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalQuantileUpper(_ q: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_upper_u(rm_measured(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func normalQuantileUpper(_ q: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_normal_quantile_upper_u_f32(rm_measured_f32(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnNormalQuantile(_ ln_p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_quantile_u(rm_measured(value: ln_p.value, std_dev: ln_p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnNormalQuantile(_ ln_p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_normal_quantile_u_f32(rm_measured_f32(value: ln_p.value, std_dev: ln_p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func binomial(_ n: Measured, _ k: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_u(rm_measured(value: n.value, std_dev: n.stdDev), rm_measured(value: k.value, std_dev: k.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func binomial(_ n: MeasuredFloat, _ k: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_u_f32(rm_measured_f32(value: n.value, std_dev: n.stdDev), rm_measured_f32(value: k.value, std_dev: k.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnBinomial(_ n: Measured, _ k: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_binomial_u(rm_measured(value: n.value, std_dev: n.stdDev), rm_measured(value: k.value, std_dev: k.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnBinomial(_ n: MeasuredFloat, _ k: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_binomial_u_f32(rm_measured_f32(value: n.value, std_dev: n.stdDev), rm_measured_f32(value: k.value, std_dev: k.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnPochhammer(_ x: Measured, _ n: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_pochhammer_u(rm_measured(value: x.value, std_dev: x.stdDev), rm_measured(value: n.value, std_dev: n.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lnPochhammer(_ x: MeasuredFloat, _ n: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_ln_pochhammer_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), rm_measured_f32(value: n.value, std_dev: n.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaIncC(_ a: Measured, _ b: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_c_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func betaIncC(_ a: MeasuredFloat, _ b: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_beta_inc_c_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func studentTCdf(_ df: Measured, _ t: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_cdf_u(rm_measured(value: df.value, std_dev: df.stdDev), rm_measured(value: t.value, std_dev: t.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func studentTCdf(_ df: MeasuredFloat, _ t: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_student_t_cdf_u_f32(rm_measured_f32(value: df.value, std_dev: df.stdDev), rm_measured_f32(value: t.value, std_dev: t.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fCdf(_ d1: Measured, _ d2: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_cdf_u(rm_measured(value: d1.value, std_dev: d1.stdDev), rm_measured(value: d2.value, std_dev: d2.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fCdf(_ d1: MeasuredFloat, _ d2: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_cdf_u_f32(rm_measured_f32(value: d1.value, std_dev: d1.stdDev), rm_measured_f32(value: d2.value, std_dev: d2.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fSf(_ d1: Measured, _ d2: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_sf_u(rm_measured(value: d1.value, std_dev: d1.stdDev), rm_measured(value: d2.value, std_dev: d2.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fSf(_ d1: MeasuredFloat, _ d2: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_f_sf_u_f32(rm_measured_f32(value: d1.value, std_dev: d1.stdDev), rm_measured_f32(value: d2.value, std_dev: d2.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func binomialCdf(_ k: Measured, _ n: Measured, _ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_cdf_u(rm_measured(value: k.value, std_dev: k.stdDev), rm_measured(value: n.value, std_dev: n.stdDev), rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func binomialCdf(_ k: MeasuredFloat, _ n: MeasuredFloat, _ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_binomial_cdf_u_f32(rm_measured_f32(value: k.value, std_dev: k.stdDev), rm_measured_f32(value: n.value, std_dev: n.stdDev), rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEn(_ n: UInt32, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_en_u(n, rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEn(_ n: UInt32, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_en_u_f32(n, rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintE1(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_e1_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintE1(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_e1_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func polygamma(_ n: UInt32, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polygamma_u(n, rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func polygamma(_ n: UInt32, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polygamma_u_f32(n, rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hurwitzZeta(_ s: Measured, _ q: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hurwitzZeta(_ s: MeasuredFloat, _ q: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hurwitz_zeta_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: q.value, std_dev: q.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func zeta(_ s: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_u(rm_measured(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func zeta(_ s: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zeta_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func zetac(_ s: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zetac_u(rm_measured(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func zetac(_ s: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_zetac_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dilog(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dilog_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dilog(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dilog_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dirichletEta(_ s: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_eta_u(rm_measured(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func dirichletEta(_ s: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_dirichlet_eta_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveH0(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h0_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveH0(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h0_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveH1(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h1_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveH1(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_h1_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveL0(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l0_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveL0(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l0_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveL1(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l1_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func struveL1(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_struve_l1_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinIntegral(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinIntegral(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sin_integral_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func cosIntegral(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func cosIntegral(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cos_integral_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinhIntegral(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinh_integral_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinhIntegral(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinh_integral_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func coshIntegral(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosh_integral_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func coshIntegral(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_cosh_integral_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEin(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ein_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEin(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ein_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEi(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEi(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEiScaled(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_scaled_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expintEiScaled(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expint_ei_scaled_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logIntegral(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logIntegral(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logIntegralOffset(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_offset_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logIntegralOffset(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log_integral_offset_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fresnelC(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_c_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fresnelC(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_c_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fresnelS(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_s_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fresnelS(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fresnel_s_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func log1pexp(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pexp_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func log1pexp(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_log1pexp_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logit(_ p: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logit_u(rm_measured(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func logit(_ p: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_logit_u_f32(rm_measured_f32(value: p.value, std_dev: p.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expit(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expit_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func expit(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_expit_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinc(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func sinc(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_sinc_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func exprel(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_exprel_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func exprel(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_exprel_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func xlogy(_ x: Measured, _ y: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlogy_u(rm_measured(value: x.value, std_dev: x.stdDev), rm_measured(value: y.value, std_dev: y.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func xlogy(_ x: MeasuredFloat, _ y: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_xlogy_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), rm_measured_f32(value: y.value, std_dev: y.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func polylog(_ s: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polylog_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func polylog(_ s: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_polylog_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fermiDirac(_ s: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func fermiDirac(_ s: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_fermi_dirac_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func boseEinstein(_ s: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bose_einstein_u(rm_measured(value: s.value, std_dev: s.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func boseEinstein(_ s: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_bose_einstein_u_f32(rm_measured_f32(value: s.value, std_dev: s.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hyp1f1(_ a: Measured, _ b: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hyp1f1(_ a: MeasuredFloat, _ b: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyp1f1_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hyperu(_ a: Measured, _ b: Measured, _ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyperu_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: b.value, std_dev: b.stdDev), rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func hyperu(_ a: MeasuredFloat, _ b: MeasuredFloat, _ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_hyperu_u_f32(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: b.value, std_dev: b.stdDev), rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lambertW0(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lambertW0(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_w0_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lambertWm1(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func lambertWm1(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_lambert_wm1_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func wrightOmega(_ x: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega_u(rm_measured(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func wrightOmega(_ x: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_wright_omega_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func voigtProfile(_ x: Measured, _ sigma: Measured, _ gamma: Measured) throws -> MeasuredResult {
        var rmOut = rm_measured_out()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_u(rm_measured(value: x.value, std_dev: x.stdDev), rm_measured(value: sigma.value, std_dev: sigma.stdDev), rm_measured(value: gamma.value, std_dev: gamma.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResult(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }

    public static func voigtProfile(_ x: MeasuredFloat, _ sigma: MeasuredFloat, _ gamma: MeasuredFloat) throws -> MeasuredResultFloat {
        var rmOut = rm_measured_out_f32()
        var rmDetail = rm_special_error_detail()
        let rmCode = rm_special_voigt_profile_u_f32(rm_measured_f32(value: x.value, std_dev: x.stdDev), rm_measured_f32(value: sigma.value, std_dev: sigma.stdDev), rm_measured_f32(value: gamma.value, std_dev: gamma.stdDev), &rmOut, &rmDetail)
        try check(rmCode, rmDetail)
        return MeasuredResultFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)
    }
}
