#include "ricemath_special.h"
#include <math.h>
#include <stdio.h>

static void show_error(const char *text, int32_t code)
{
    (void)printf("%s: code %d, kind %d, position %d, name %s\n", text, (int)code,
                 (int)rm_special_error_kind(code), (int)(code >> 8),
                 rm_special_error_kind_name(code));
}

static void show(const char *text, int32_t code, double value, int digits)
{
    if (code == 0) {
        (void)printf("%s = %.*g\n", text, digits, value);
    } else {
        show_error(text, code);
    }
}

int main(void)
{
    double v = 0.0;
    double inv = 0.0;
    float f = 0.0f;
    rm_special_error_detail detail;

    show("gamma(4.5)", rm_special_gamma(4.5, &v, NULL), v, 17);
    show("ln_gamma(100)", rm_special_ln_gamma(100.0, &v, NULL), v, 17);
    show("erf(0.5)", rm_special_erf(0.5, &v, NULL), v, 17);
    show("erf_inv(erf(0.5))", rm_special_erf_inv(v, &inv, NULL), inv, 17);
    show("gamma_p(2.5, 1.5)", rm_special_gamma_p(2.5, 1.5, &v, NULL), v, 17);
    show("beta_inc(2.5, 3.5, 0.4)", rm_special_beta_inc(2.5, 3.5, 0.4, &v, NULL), v, 17);
    show("gamma_f32(4.5)", rm_special_gamma_f32(4.5f, &f, NULL), (double)f, 9);
    show_error("gamma(-3)", rm_special_gamma(-3.0, &v, NULL));
    show_error("gamma_p(2.5, NaN)", rm_special_gamma_p(2.5, (double)NAN, &v, &detail));
    (void)printf("detail field %s\n", detail.field);
    return 0;
}
