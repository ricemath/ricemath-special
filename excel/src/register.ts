import { load } from "../../wasm/js/special.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as airyBessel from "./airy_bessel.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: number[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations: Record<string, (...args: number[]) => unknown> = {
  ERF: functions.erf,
  ERFC: functions.erfc,
  ERFCX: functions.erfcx,
  DAWSON: functions.dawson,
  ERFI: functions.erfi,
  LN_ERFC: functions.ln_erfc,
  NORMAL_CDF: functions.normal_cdf,
  LN_NORMAL_CDF: functions.ln_normal_cdf,
  ERF_INV: functions.erf_inv,
  ERFC_INV: functions.erfc_inv,
  NORMAL_QUANTILE: functions.normal_quantile,
  NORMAL_QUANTILE_UPPER: functions.normal_quantile_upper,
  LN_NORMAL_QUANTILE: functions.ln_normal_quantile,
  GAMMA: functions.gamma,
  LN_GAMMA: functions.ln_gamma,
  GAMMA_SIGN: functions.gamma_sign,
  BETA: functions.beta,
  LN_BETA: functions.ln_beta,
  GAMMA_RATIO: functions.gamma_ratio,
  POCHHAMMER: functions.pochhammer,
  BINOMIAL: functions.binomial,
  LN_BINOMIAL: functions.ln_binomial,
  LN_POCHHAMMER: functions.ln_pochhammer,
  BETA_INC: functions.beta_inc,
  BETA_INC_C: functions.beta_inc_c,
  STUDENT_T_CDF: functions.student_t_cdf,
  F_CDF: functions.f_cdf,
  F_SF: functions.f_sf,
  BINOMIAL_CDF: functions.binomial_cdf,
  BETA_INC_INV: functions.beta_inc_inv,
  EXPINT_EN: functions.expint_en,
  EXPINT_E1: functions.expint_e1,
  GAMMA_P: functions.gamma_p,
  GAMMA_Q: functions.gamma_q,
  GAMMA_P_INV: functions.gamma_p_inv,
  GAMMA_Q_INV: functions.gamma_q_inv,
  DIGAMMA: functions.digamma,
  TRIGAMMA: functions.trigamma,
  POLYGAMMA: functions.polygamma,
  HURWITZ_ZETA: functions.hurwitz_zeta,
  ZETA: functions.zeta,
  ZETAC: functions.zetac,
  DILOG: functions.dilog,
  DIRICHLET_ETA: functions.dirichlet_eta,
  STRUVE_H0: functions.struve_h0,
  STRUVE_H1: functions.struve_h1,
  STRUVE_L0: functions.struve_l0,
  STRUVE_L1: functions.struve_l1,
  AIRY_AI: airyBessel.airy_ai,
  AIRY_AIP: airyBessel.airy_aip,
  AIRY_BI: airyBessel.airy_bi,
  AIRY_BIP: airyBessel.airy_bip,
  AIRY_AIE: airyBessel.airy_aie,
  AIRY_AIPE: airyBessel.airy_aipe,
  AIRY_BIE: airyBessel.airy_bie,
  AIRY_BIPE: airyBessel.airy_bipe,
  BESSEL_J0: airyBessel.bessel_j0,
  BESSEL_J1: airyBessel.bessel_j1,
  BESSEL_Y0: airyBessel.bessel_y0,
  BESSEL_Y1: airyBessel.bessel_y1,
  BESSEL_I0: airyBessel.bessel_i0,
  BESSEL_I1: airyBessel.bessel_i1,
  BESSEL_I0E: airyBessel.bessel_i0e,
  BESSEL_I1E: airyBessel.bessel_i1e,
  BESSEL_K0: airyBessel.bessel_k0,
  BESSEL_K1: airyBessel.bessel_k1,
  BESSEL_K0E: airyBessel.bessel_k0e,
  BESSEL_K1E: airyBessel.bessel_k1e,
  BESSEL_JN: airyBessel.bessel_jn,
  BESSEL_YN: airyBessel.bessel_yn,
  BESSEL_IN: airyBessel.bessel_in,
  BESSEL_INE: airyBessel.bessel_ine,
  BESSEL_KN: airyBessel.bessel_kn,
  BESSEL_KNE: airyBessel.bessel_kne,
  SPHERICAL_BESSEL_J: airyBessel.spherical_bessel_j,
  SPHERICAL_BESSEL_Y: airyBessel.spherical_bessel_y,
  AIRY: airyBessel.airy,
  AIRY_SCALED: airyBessel.airy_scaled,
  BESSEL_J_FILL: airyBessel.bessel_j_fill,
  BESSEL_Y_FILL: airyBessel.bessel_y_fill,
  BESSEL_I_FILL: airyBessel.bessel_i_fill,
  BESSEL_IE_FILL: airyBessel.bessel_ie_fill,
  BESSEL_K_FILL: airyBessel.bessel_k_fill,
  BESSEL_KE_FILL: airyBessel.bessel_ke_fill,
  AIRY_AI_ZEROS: airyBessel.airy_ai_zeros,
  AIRY_AIP_ZEROS: airyBessel.airy_aip_zeros,
  AIRY_BI_ZEROS: airyBessel.airy_bi_zeros,
  AIRY_BIP_ZEROS: airyBessel.airy_bip_zeros,
  // Each _U function is named after its plain function: ERF_U beside ERF.
  ...Object.fromEntries(Object.entries(uncertain).map(([name, fn]) => [name.toUpperCase(), fn])),
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_special_wasm.wasm", import.meta.url));
  if (!response.ok)
    throw new Error(`Cannot load special functions: HTTP ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
