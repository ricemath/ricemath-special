#include "ricemath_special.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>

static int checks = 0;
static int failed = 0;

static void check(const char *name, int condition)
{
    ++checks;
    if (!condition) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}

static void near(const char *name, int32_t code, double actual, double expected, double tolerance)
{
    check(name, code == 0 && isfinite(actual) &&
          fabs(actual - expected) <= tolerance * (expected == 0.0 ? 1.0 : fabs(expected)));
}

#define VALUE(S, name, expected, tolerance, ...) do { \
    int32_t code = rm_special_##name##S(__VA_ARGS__, &out, NULL); \
    near(#name #S, code, (double)out, (expected), (tolerance)); \
} while (0)

#define EXERCISE(S, T, tolerance, inverse_tolerance) \
static void exercise##S(void) \
{ \
    T out = (T)0; \
    T u = (T)0; \
    T v = (T)0; \
    const double pi = acos(-1.0); \
    VALUE(S, gamma, 24.0, tolerance, (T)5); \
    VALUE(S, ln_gamma, 0.0, tolerance, (T)1); \
    VALUE(S, gamma_sign, -1.0, tolerance, (T)-0.5); \
    VALUE(S, digamma, -0.5772156649015329, tolerance, (T)1); \
    VALUE(S, trigamma, pi * pi / 6.0, tolerance, (T)1); \
    VALUE(S, beta, 1.0 / 12.0, tolerance, (T)2, (T)3); \
    VALUE(S, ln_beta, 0.0, tolerance, (T)1, (T)1); \
    VALUE(S, gamma_ratio, 12.0, tolerance, (T)5, (T)3); \
    VALUE(S, pochhammer, 12.0, tolerance, (T)3, (T)2); \
    VALUE(S, erf, erf(0.5), tolerance, (T)0.5); u = out; \
    VALUE(S, erfc, erfc(0.5), tolerance, (T)0.5); v = out; \
    near("erf + erfc" #S, 0, (double)u + (double)v, 1.0, tolerance); \
    VALUE(S, erf_inv, 0.5, inverse_tolerance, u); \
    VALUE(S, erfc_inv, 0.5, inverse_tolerance, v); \
    VALUE(S, erfcx, 1.0, tolerance, (T)0); \
    VALUE(S, dawson, 0.0, tolerance, (T)0); \
    VALUE(S, gamma_p, 1.0 - exp(-1.0), tolerance, (T)1, (T)1); \
    check("gamma_p status" #S, rm_special_gamma_p##S((T)2.5, (T)1.5, &u, NULL) == 0); \
    check("gamma_q status" #S, rm_special_gamma_q##S((T)2.5, (T)1.5, &v, NULL) == 0); \
    near("gamma_p + gamma_q" #S, 0, (double)u + (double)v, 1.0, tolerance); \
    VALUE(S, gamma_p_inv, 1.5, inverse_tolerance, (T)2.5, u); \
    VALUE(S, gamma_q_inv, 1.5, inverse_tolerance, (T)2.5, v); \
    VALUE(S, beta_inc, 0.3, tolerance, (T)1, (T)1, (T)0.3); \
    check("beta_inc status" #S, rm_special_beta_inc##S((T)2.5, (T)3.5, (T)0.4, &u, NULL) == 0); \
    VALUE(S, beta_inc_inv, 0.4, inverse_tolerance, (T)2.5, (T)3.5, u); \
    out = (T)42; \
    check("gamma NaN" #S, rm_special_gamma##S((T)NAN, &out, NULL) == 257); \
    check("gamma preserves output" #S, out == (T)42); \
    check("gamma_p NaN" #S, rm_special_gamma_p##S((T)2.5, (T)NAN, &out, NULL) == 513); \
    check("gamma pole" #S, rm_special_gamma##S((T)-3, &out, NULL) == 2); \
    check("beta null output" #S, rm_special_beta##S((T)2, (T)3, NULL, NULL) == 772); \
    check("errors preserve output" #S, out == (T)42); \
}

EXERCISE(, double, 1e-13, 1e-9)
EXERCISE(_f32, float, 1e-5, 1e-3)

#define EXTRA_EXERCISE(S, T, inverse_tolerance) \
static void extra_exercise##S(void) \
{ \
    T out = (T)0; \
    VALUE(S, erfi, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, ln_erfc, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, normal_cdf, 0.5, inverse_tolerance, (T)0); \
    VALUE(S, ln_normal_cdf, log(0.5), inverse_tolerance, (T)0); \
    VALUE(S, normal_quantile, 0.0, inverse_tolerance, (T)0.5); \
    VALUE(S, normal_quantile_upper, 0.0, inverse_tolerance, (T)0.5); \
    VALUE(S, ln_normal_quantile, 0.0, inverse_tolerance, (T)log(0.5)); \
    VALUE(S, binomial, 10.0, inverse_tolerance, (T)5, (T)2); \
    VALUE(S, ln_binomial, log(10.0), inverse_tolerance, (T)5, (T)2); \
    VALUE(S, ln_pochhammer, log(12.0), inverse_tolerance, (T)3, (T)2); \
}

EXTRA_EXERCISE(, double, 1e-9)
EXTRA_EXERCISE(_f32, float, 1e-3)

#define PART3_EXERCISE(S, T, inverse_tolerance) \
static void part3_exercise##S(void) \
{ \
    T out = (T)0; \
    VALUE(S, beta_inc_c, 0.75, inverse_tolerance, (T)1, (T)1, (T)0.25); \
    VALUE(S, student_t_cdf, 0.5, inverse_tolerance, (T)3, (T)0); \
    VALUE(S, f_cdf, 0.5, inverse_tolerance, (T)2, (T)2, (T)1); \
    VALUE(S, f_sf, 0.5, inverse_tolerance, (T)2, (T)2, (T)1); \
    VALUE(S, binomial_cdf, 0.5, inverse_tolerance, (T)0, (T)1, (T)0.5); \
    VALUE(S, expint_en, 1.0, inverse_tolerance, 2, (T)0); \
    VALUE(S, polygamma, acos(-1.0) * acos(-1.0) / 6.0, inverse_tolerance, 1, (T)1); \
    VALUE(S, hurwitz_zeta, acos(-1.0) * acos(-1.0) / 6.0, inverse_tolerance, (T)2, (T)1); \
    VALUE(S, zeta, -0.5, inverse_tolerance, (T)0); \
    VALUE(S, zetac, -1.5, inverse_tolerance, (T)0); \
    VALUE(S, dilog, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, dirichlet_eta, 0.5, inverse_tolerance, (T)0); \
    VALUE(S, struve_h0, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, struve_h1, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, struve_l0, 0.0, inverse_tolerance, (T)0); \
    VALUE(S, struve_l1, 0.0, inverse_tolerance, (T)0); \
    check("expint_e1 status" #S, rm_special_expint_e1##S((T)1, &out, NULL) == 0 && out > (T)0 && out < (T)1); \
}

PART3_EXERCISE(, double, 1e-9)
PART3_EXERCISE(_f32, float, 1e-3)

static void detail_checks(void)
{
    rm_special_error_detail d;
    double out = 0.0;
    int32_t code;
    int all_zero = 1;
    check("detail size", sizeof d == 208);
    check("detail offsets", offsetof(rm_special_error_detail, code) == 0 &&
          offsetof(rm_special_error_detail, set) == 4 && offsetof(rm_special_error_detail, expected) == 8 &&
          offsetof(rm_special_error_detail, found) == 16 && offsetof(rm_special_error_detail, index) == 24 &&
          offsetof(rm_special_error_detail, expected_value) == 32 &&
          offsetof(rm_special_error_detail, found_value) == 40 &&
          offsetof(rm_special_error_detail, field) == 48 && offsetof(rm_special_error_detail, reason) == 80);
    code = rm_special_gamma((double)NAN, &out, &d);
    check("detail NaN code", code == 257 && d.code == 257);
    check("detail NaN field", strcmp(d.field, "x") == 0);
    check("detail NaN reason", strcmp(d.reason, "must be finite") == 0);
    check("detail NaN set", d.set == 0);
    code = rm_special_gamma(-3.0, &out, &d);
    check("detail pole", code == 2 && d.field[0] == '\0' && d.reason[0] != '\0');
    memset(&d, 0xff, sizeof d);
    code = rm_special_gamma(4.5, &out, &d);
    for (size_t i = 0; i < sizeof d; ++i) {
        if (((const unsigned char *)&d)[i] != 0) { all_zero = 0; }
    }
    check("detail success all bytes zero", code == 0 && all_zero);
    check("detail success zero", code == 0 && d.code == 0 && d.set == 0 && d.field[0] == '\0' &&
          d.reason[0] == '\0' && d.expected == 0 && d.found == 0 && d.index == 0 &&
          d.expected_value == 0.0 && d.found_value == 0.0);
}

int main(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"
    };
    detail_checks();
    exercise();
    exercise_f32();
    extra_exercise();
    extra_exercise_f32();
    part3_exercise();
    part3_exercise_f32();
    check("error kind 257", rm_special_error_kind(257) == 1);
    check("error name 257", strcmp(rm_special_error_kind_name(257), "invalid_input") == 0);
    for (int32_t i = 0; i <= 6; ++i) {
        check(names[i], strcmp(rm_special_error_kind_name(i), names[i]) == 0);
    }
    check("unknown kind", strcmp(rm_special_error_kind_name(99), "unknown") == 0);
    check("version", rm_special_version()[0] != '\0');
    (void)printf("%d checks\n", checks);
    return failed;
}
