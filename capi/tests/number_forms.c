/* Number forms through the C99 ABI, including output preservation on errors. */
#include "ricemath_special.h"
#include <assert.h>
#include <float.h>
#include <stddef.h>

int main(void) {
    float single = 42.0f;
    double out = 42.0;
    rm_special_error_detail detail;
    assert(rm_special_gamma_f32(5.0f, &single, NULL) == 0 && single == 24.0f);
    assert(rm_special_gamma_i64(INT64_C(5), &out, NULL) == 0 && out == 24.0);
    assert(rm_special_gamma_as_ratio((rm_ratio){5, 1}, &out, NULL) == 0 && out == 24.0);
    out = 42.0;
    assert(rm_special_gamma_i64(INT64_C(9007199254740993), &out, &detail) == 257);
    assert(out == 42.0 && detail.code == 257 && detail.set == 0);
    assert(rm_special_gamma_as_ratio((rm_ratio){1, 0}, &out, &detail) == 257);
    assert(out == 42.0 && detail.code == 257);
    assert(rm_special_gamma_as_ratio((rm_ratio){-5, -1}, &out, NULL) == 0 && out == 24.0);
    assert(rm_special_gamma_i64(INT64_C(5), NULL, &detail) == 516);
    single = 42.0f;
    assert(rm_special_gamma_f32(36.0f, &single, NULL) == 2 && single == 42.0f);
    assert((rm_special_gamma_f32(FLT_MAX, &single, NULL) & 255) == 2);
    return 0;
}
