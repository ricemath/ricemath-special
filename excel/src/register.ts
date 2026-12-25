import { load } from "../../wasm/js/special.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations: Record<string, (...args: never[]) => unknown> = {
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
  FRESNEL_C: functions.fresnel_c,
  FRESNEL_S: functions.fresnel_s,
  FRESNEL_F: functions.fresnel_f,
  FRESNEL_G: functions.fresnel_g,
  SIN_INTEGRAL: functions.sin_integral,
  SIN_INTEGRAL_SI: functions.sin_integral_si,
  COS_INTEGRAL: functions.cos_integral,
  COS_INTEGRAL_CIN: functions.cos_integral_cin,
  SINH_INTEGRAL: functions.sinh_integral,
  COSH_INTEGRAL: functions.cosh_integral,
  TRIG_INTEGRAL_F: functions.trig_integral_f,
  TRIG_INTEGRAL_G: functions.trig_integral_g,
  EXPINT_EIN: functions.expint_ein,
  EXPINT_EI: functions.expint_ei,
  EXPINT_EI_SCALED: functions.expint_ei_scaled,
  LOG_INTEGRAL: functions.log_integral,
  LOG_INTEGRAL_OFFSET: functions.log_integral_offset,
  FRESNEL: functions.fresnel,
  SIN_COS_INTEGRAL: functions.sin_cos_integral,
  LOG1PEXP: functions.log1pexp,
  LOG1MEXP: functions.log1mexp,
  LOGADDEXP: functions.logaddexp,
  LOGSUBEXP: functions.logsubexp,
  LOGSUMEXP: functions.logsumexp,
  LOGSUMEXP_WEIGHTED: functions.logsumexp_weighted,
  LOGIT: functions.logit,
  EXPIT: functions.expit,
  LOG_EXPIT: functions.log_expit,
  XLOGY: functions.xlogy,
  XLOG1PY: functions.xlog1py,
  ENTR: functions.entr,
  REL_ENTR: functions.rel_entr,
  SINC: functions.sinc,
  SINC_PI: functions.sinc_pi,
  COSM1: functions.cosm1,
  EXPREL: functions.exprel,
  POWM1: functions.powm1,
  SQRT1PM1: functions.sqrt1pm1,
  LOG1PMX: functions.log1pmx,
  HYPOT3: functions.hypot3,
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
