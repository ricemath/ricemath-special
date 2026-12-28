// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
@testable import RiceMathSpecial

typealias ReplayCall = @Sendable ([Double], [Double?]) throws -> (Double, Double, [Double])

let replayTable: [String: ReplayCall] = [
    "bessel_j_nu": { x, sd in
        let r = try Special.besselJNu(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "bessel_y_nu": { x, sd in
        let r = try Special.besselYNu(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "bessel_i_nu": { x, sd in
        let r = try Special.besselINu(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "bessel_k_nu": { x, sd in
        let r = try Special.besselKNu(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "bessel_i_nu_scaled": { x, sd in
        let r = try Special.besselINuScaled(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "bessel_k_nu_scaled": { x, sd in
        let r = try Special.besselKNuScaled(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "gamma": { x, sd in
        let r = try Special.gamma(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.gammaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_gamma": { x, sd in
        let r = try Special.lnGamma(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.lnGammaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "digamma": { x, sd in
        let r = try Special.digamma(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.digammaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "trigamma": { x, sd in
        let r = try Special.trigamma(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.trigammaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erf": { x, sd in
        let r = try Special.erf(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erfc": { x, sd in
        let r = try Special.erfc(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfcPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erfcx": { x, sd in
        let r = try Special.erfcx(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfcxPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "dawson": { x, sd in
        let r = try Special.dawson(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.dawsonPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erf_inv": { x, sd in
        let r = try Special.erfInv(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfInvPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erfc_inv": { x, sd in
        let r = try Special.erfcInv(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfcInvPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "beta": { x, sd in
        let r = try Special.beta(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.betaPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_beta": { x, sd in
        let r = try Special.lnBeta(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.lnBetaPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "gamma_ratio": { x, sd in
        let r = try Special.gammaRatio(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.gammaRatioPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "pochhammer": { x, sd in
        let r = try Special.pochhammer(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.pochhammerPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "gamma_p": { x, sd in
        let r = try Special.gammaP(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.gammaPPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "gamma_q": { x, sd in
        let r = try Special.gammaQ(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.gammaQPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "gamma_p_inv": { x, sd in
        let r = try Special.gammaPInv(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.gammaPInvPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "gamma_q_inv": { x, sd in
        let r = try Special.gammaQInv(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.gammaQInvPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "beta_inc": { x, sd in
        let r = try Special.betaInc(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.betaIncPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "beta_inc_inv": { x, sd in
        let r = try Special.betaIncInv(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.betaIncInvPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "erfi": { x, sd in
        let r = try Special.erfi(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.erfiPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_erfc": { x, sd in
        let r = try Special.lnErfc(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.lnErfcPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "normal_cdf": { x, sd in
        let r = try Special.normalCdf(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.normalCdfPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_normal_cdf": { x, sd in
        let r = try Special.lnNormalCdf(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.lnNormalCdfPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "normal_quantile": { x, sd in
        let r = try Special.normalQuantile(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.normalQuantilePropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "normal_quantile_upper": { x, sd in
        let r = try Special.normalQuantileUpper(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.normalQuantileUpperPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_normal_quantile": { x, sd in
        let r = try Special.lnNormalQuantile(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.lnNormalQuantilePropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "binomial": { x, sd in
        let r = try Special.binomial(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.binomialPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_binomial": { x, sd in
        let r = try Special.lnBinomial(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.lnBinomialPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "ln_pochhammer": { x, sd in
        let r = try Special.lnPochhammer(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.lnPochhammerPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "beta_inc_c": { x, sd in
        let r = try Special.betaIncC(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.betaIncCPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "student_t_cdf": { x, sd in
        let r = try Special.studentTCdf(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.studentTCdfPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "f_cdf": { x, sd in
        let r = try Special.fCdf(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.fCdfPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "f_sf": { x, sd in
        let r = try Special.fSf(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.fSfPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "binomial_cdf": { x, sd in
        let r = try Special.binomialCdf(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        let g = try Special.binomialCdfPropagate(x[0], x[1], [Measured(x[2], stdDev: sd[2] ?? 0)])
        let pad = [Double](repeating: 0, count: 2)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expint_en": { x, sd in
        let r = try Special.expintEn(UInt32(x[0]), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.expintEnPropagate(UInt32(x[0]), [Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 1)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expint_e1": { x, sd in
        let r = try Special.expintE1(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.expintE1Propagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "polygamma": { x, sd in
        let r = try Special.polygamma(UInt32(x[0]), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.polygammaPropagate(UInt32(x[0]), [Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 1)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "hurwitz_zeta": { x, sd in
        let r = try Special.hurwitzZeta(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.hurwitzZetaPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "zeta": { x, sd in
        let r = try Special.zeta(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.zetaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "zetac": { x, sd in
        let r = try Special.zetac(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.zetacPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "dilog": { x, sd in
        let r = try Special.dilog(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.dilogPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "dirichlet_eta": { x, sd in
        let r = try Special.dirichletEta(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.dirichletEtaPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "struve_h0": { x, sd in
        let r = try Special.struveH0(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.struveH0Propagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "struve_h1": { x, sd in
        let r = try Special.struveH1(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.struveH1Propagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "struve_l0": { x, sd in
        let r = try Special.struveL0(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.struveL0Propagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "struve_l1": { x, sd in
        let r = try Special.struveL1(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.struveL1Propagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "sin_integral": { x, sd in
        let r = try Special.sinIntegral(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.sinIntegralPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "cos_integral": { x, sd in
        let r = try Special.cosIntegral(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.cosIntegralPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "sinh_integral": { x, sd in
        let r = try Special.sinhIntegral(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.sinhIntegralPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "cosh_integral": { x, sd in
        let r = try Special.coshIntegral(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.coshIntegralPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expint_ein": { x, sd in
        let r = try Special.expintEin(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.expintEinPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expint_ei": { x, sd in
        let r = try Special.expintEi(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.expintEiPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expint_ei_scaled": { x, sd in
        let r = try Special.expintEiScaled(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.expintEiScaledPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "log_integral": { x, sd in
        let r = try Special.logIntegral(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.logIntegralPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "log_integral_offset": { x, sd in
        let r = try Special.logIntegralOffset(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.logIntegralOffsetPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "fresnel_c": { x, sd in
        let r = try Special.fresnelC(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.fresnelCPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "fresnel_s": { x, sd in
        let r = try Special.fresnelS(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.fresnelSPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "log1pexp": { x, sd in
        let r = try Special.log1pexp(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.log1pexpPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "logit": { x, sd in
        let r = try Special.logit(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.logitPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "expit": { x, sd in
        let r = try Special.expit(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.expitPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "sinc": { x, sd in
        let r = try Special.sinc(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.sincPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "exprel": { x, sd in
        let r = try Special.exprel(Measured(x[0], stdDev: sd[0] ?? 0))
        let g = try Special.exprelPropagate([Measured(x[0], stdDev: sd[0] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "xlogy": { x, sd in
        let r = try Special.xlogy(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.xlogyPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "polylog": { x, sd in
        let r = try Special.polylog(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.polylogPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "fermi_dirac": { x, sd in
        let r = try Special.fermiDirac(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.fermiDiracPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "bose_einstein": { x, sd in
        let r = try Special.boseEinstein(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0))
        let g = try Special.boseEinsteinPropagate([Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0)])
        let pad = [Double](repeating: 0, count: 0)
        return (r.value, r.stdDev, pad + g.gradient)
    },
    "hyp1f1": { x, sd in
        let r = try Special.hyp1f1(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "hyperu": { x, sd in
        let r = try Special.hyperu(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "lambert_w0": { x, sd in
        let r = try Special.lambertW0(Measured(x[0], stdDev: sd[0] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "lambert_wm1": { x, sd in
        let r = try Special.lambertWm1(Measured(x[0], stdDev: sd[0] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "wright_omega": { x, sd in
        let r = try Special.wrightOmega(Measured(x[0], stdDev: sd[0] ?? 0))
        return (r.value, r.stdDev, [])
    },
    "voigt_profile": { x, sd in
        let r = try Special.voigtProfile(Measured(x[0], stdDev: sd[0] ?? 0), Measured(x[1], stdDev: sd[1] ?? 0), Measured(x[2], stdDev: sd[2] ?? 0))
        return (r.value, r.stdDev, [])
    },
]
