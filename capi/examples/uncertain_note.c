/* C99 example: plain and measured calls side by side, and how to read note.
 * Build: cc -std=c99 -I capi/include uncertain_note.c libricemath_special_capi.a -lm -ldl -lpthread
 * Prints "uncertain_note ok" and returns 0 when every check holds. */
#include "ricemath_special_uncertain.h"
#include <stdio.h>
#include <string.h>

/* Print one measured result. A nonzero note is read even when the status is 0. */
static int report(const char *name, int32_t status, const rm_measured_out *r)
{
    if (status != 0) {
        (void)printf("%s: error %d (%s)\n", name, (int)status,
                     rm_special_error_kind_name(status));
        return 0;
    }
    if ((r->note & 255) == RM_SPECIAL_NOTE_UNAVAILABLE) {
        /* The output has no usable value: do not show it as a measurement. */
        (void)printf("%s: no value (%s)\n", name, rm_special_note_text(r->note));
        return 0;
    }
    (void)printf("%s = %.6g +- %.3g", name, r->value, r->std_dev);
    if (r->note != 0) {
        (void)printf(" [%s]", rm_special_note_text(r->note));
    }
    (void)printf("\n");
    return r->note;
}

int main(void)
{
    int failures = 0;
    double plain = 0.0;
    rm_measured_out m;
    rm_measured_out w;
    rm_measured x = {4.5, 0.1};
    rm_measured edge = {0.999, 0.01};
    rm_measured_out fake;

    /* Side by side: the plain call and the measured call. */
    if (rm_special_gamma(4.5, &plain, NULL) != 0) {
        failures++;
    }
    (void)printf("plain gamma(4.5) = %.6g\n", plain);
    if (rm_special_gamma_u(x, &m, NULL) != 0 || m.note != 0 || !(m.std_dev > 0.0)) {
        failures++;
    }
    (void)report("gamma_u(4.5 +- 0.1)", 0, &m);
    if (!(plain <= m.value && plain >= m.value)) {
        failures++;
    }

    /* A warning: status 0, and the note names near_limit at input 1. */
    if (rm_special_erf_inv_u(edge, &w, NULL) != 0 ||
        w.note != RM_SPECIAL_NOTE_NEAR_LIMIT + 256 * 1) {
        failures++;
    }
    if (report("erf_inv_u(0.999 +- 0.01)", 0, &w) == 0) {
        failures++;
    }

    /* An unavailable output: the value is not shown. */
    fake.value = 1.0;
    fake.std_dev = 1.0;
    fake.note = RM_SPECIAL_NOTE_UNAVAILABLE + 256 * 1;
    (void)report("unavailable output", 0, &fake);
    if (strstr(rm_special_note_text(fake.note), "unavailable") == NULL) {
        failures++;
    }

    /* An error: a negative std_dev leaves the output unchanged. */
    {
        rm_measured bad = {4.5, -1.0};
        rm_measured_out keep = m;
        if (rm_special_gamma_u(bad, &keep, NULL) != 1 + 256 * 1 ||
            !(keep.value <= m.value && keep.value >= m.value) ||
            !(keep.std_dev <= m.std_dev && keep.std_dev >= m.std_dev) || keep.note != m.note) {
            failures++;
        }
        (void)report("gamma_u(4.5 +- -1)", 1 + 256 * 1, &keep);
    }
    if (failures == 0) {
        (void)printf("uncertain_note ok\n");
    }
    return failures == 0 ? 0 : 1;
}
