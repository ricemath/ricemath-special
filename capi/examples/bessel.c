/* Copyright (c) 2026 Kevin J. Rice */
#include "ricemath_special_bessel.h"
#include <stdio.h>

int main(void) {
    double value = 0.0;
    rm_special_error_detail detail;
    const int32_t status = rm_special_bessel_j_nu(0.0, 0.0, &value, &detail);
    if (status != RM_SPECIAL_OK) {
        (void)fprintf(stderr, "%s\n", detail.reason);
        return 1;
    }
    (void)printf("J0(0) = %.0f\n", value);
    return 0;
}
