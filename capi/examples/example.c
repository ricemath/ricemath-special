#include "ricemath_special.h"
#include <math.h>
#include <stdio.h>

static void show_error(const char *text, int32_t code)
{
    (void)printf("%s: code %d, kind %d, position %d, name %s\n", text, (int)code,
                 (int)rm_special_error_kind(code), (int)(code >> 8),
                 rm_special_error_kind_name(code));
}

int main(void)
{
    double v = 0.0, inv = 0.0;
    float f = 0.0f;
    rm_special_error_detail detail;
    int32_t code;

    if (rm_special_gamma(4.5, &v, NULL) == 0) (void)printf("gamma(4.5) = %.17g\n", v);
    if (rm_special_ln_gamma(100.0, &v, NULL) == 0) (void)printf("ln_gamma(100) = %.17g\n", v);
    if (rm_special_erf(0.5, &v, NULL) == 0) (void)printf("erf(0.5) = %.17g\n", v);
    if (rm_special_erf_inv(v, &inv, NULL) == 0) (void)printf("erf_inv(erf(0.5)) = %.17g\n", inv);
    if (rm_special_gamma_p(2.5, 1.5, &v, NULL) == 0) (void)printf("gamma_p(2.5, 1.5) = %.17g\n", v);
    if (rm_special_beta_inc(2.5, 3.5, 0.4, &v, NULL) == 0) {
        (void)printf("beta_inc(2.5, 3.5, 0.4) = %.17g\n", v);
    }
    if (rm_special_gamma_f32(4.5f, &f, NULL) == 0) (void)printf("gamma_f32(4.5) = %.9g\n", (double)f);

    code = rm_special_gamma(-3.0, &v, NULL);
    show_error("gamma(-3)", code);
    code = rm_special_gamma_p(2.5, (double)NAN, &v, &detail);
    show_error("gamma_p(2.5, NaN)", code);
    (void)printf("detail field %s\n", detail.field);
    return 0;
}
