/* C99 test of the measured _u exports. Usage: measured <uncertain_reference.tsv>.
 * Prints "measured ok" and returns 0 when every check holds. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_special_uncertain.h"

static int failures;

static void check(int ok, int line, const char *text)
{
    if (!ok) {
        printf("FAIL line %d: %s\n", line, text);
        failures++;
    }
}
#define CHECK(c) check((c) != 0, __LINE__, #c)

static int same_bytes(const void *a, const void *b, size_t n)
{
    return memcmp(a, b, n) == 0;
}
static int same64(double a, double b)
{
    return same_bytes(&a, &b, sizeof a);
}
static int same32(float a, float b)
{
    return same_bytes(&a, &b, sizeof a);
}
static int same_out(const rm_measured_out *a, const rm_measured_out *b)
{
    return same64(a->value, b->value) && same64(a->std_dev, b->std_dev) && a->note == b->note;
}
static int same_out32(const rm_measured_out_f32 *a, const rm_measured_out_f32 *b)
{
    return same32(a->value, b->value) && same32(a->std_dev, b->std_dev) && a->note == b->note;
}

/* One input: nominal bits equal the plain call, the rest equals propagation. */
static void one_input(void)
{
    static const double xs[] = {0.7, 1.5, 3.25, 6.0};
    size_t i;
    for (i = 0; i < sizeof xs / sizeof xs[0]; i++) {
        rm_measured in = {0, 0};
        rm_measured_f32 in32 = {0, 0};
        rm_measured_out u;
        rm_measured_out p;
        rm_measured_out_f32 u32;
        rm_measured_out_f32 p32;
        double plain;
        float plain32;
        in.value = xs[i];
        in.std_dev = 0.01;
        in32.value = (float)xs[i];
        in32.std_dev = 0.01f;
        CHECK(rm_special_gamma(xs[i], &plain, NULL) == 0);
        CHECK(rm_special_gamma_u(in, &u, NULL) == 0);
        CHECK(rm_special_gamma_propagate(&in, NULL, &p, NULL, NULL) == 0);
        CHECK(same_out(&u, &p) && same64(u.value, plain));
        CHECK(rm_special_gamma_f32((float)xs[i], &plain32, NULL) == 0);
        CHECK(rm_special_gamma_u_f32(in32, &u32, NULL) == 0);
        CHECK(rm_special_gamma_propagate_f32(&in32, NULL, &p32, NULL, NULL) == 0);
        CHECK(same_out32(&u32, &p32) && same32(u32.value, plain32));
        /* all-exact input: zero deviation */
        in.std_dev = 0.0;
        in32.std_dev = 0.0f;
        CHECK(rm_special_gamma_u(in, &u, NULL) == 0 && u.std_dev == 0.0);
        CHECK(rm_special_gamma_u_f32(in32, &u32, NULL) == 0 && u32.std_dev == 0.0f);
    }
}

/* Two inputs: independent propagation; an exact input adds no variance. */
static void two_inputs(void)
{
    rm_measured a = {2.5, 0.1};
    rm_measured b = {3.5, 0.2};
    rm_measured in[2];
    rm_measured_out u;
    rm_measured_out p;
    rm_measured_f32 a32 = {2.5f, 0.1f};
    rm_measured_f32 b32 = {3.5f, 0.2f};
    rm_measured_f32 in32[2];
    rm_measured_out_f32 u32;
    rm_measured_out_f32 p32;
    in[0] = a;
    in[1] = b;
    CHECK(rm_special_beta_u(a, b, &u, NULL) == 0);
    CHECK(rm_special_beta_propagate(in, NULL, &p, NULL, NULL) == 0);
    CHECK(same_out(&u, &p));
    in32[0] = a32;
    in32[1] = b32;
    CHECK(rm_special_beta_u_f32(a32, b32, &u32, NULL) == 0);
    CHECK(rm_special_beta_propagate_f32(in32, NULL, &p32, NULL, NULL) == 0);
    CHECK(same_out32(&u32, &p32));
    b.std_dev = 0.0;
    in[1] = b;
    CHECK(rm_special_beta_u(a, b, &u, NULL) == 0);
    CHECK(rm_special_beta_propagate(in, NULL, &p, NULL, NULL) == 0);
    CHECK(same_out(&u, &p) && u.std_dev > 0.0);
    a.std_dev = 0.0;
    CHECK(rm_special_beta_u(a, b, &u, NULL) == 0 && u.std_dev == 0.0);
}

/* Integer order, three real inputs and counts. */
static void shapes(void)
{
    rm_measured x = {2.0, 0.05};
    rm_measured a = {2.0, 0.1};
    rm_measured b = {3.0, 0.1};
    rm_measured p = {0.4, 0.01};
    rm_measured k = {3.0, 0.0};
    rm_measured n = {10.0, 0.0};
    rm_measured_out o;
    rm_measured_out o2;
    rm_measured_f32 x32 = {1.0f, 0.1f};
    rm_measured_out_f32 o32;
    double plain;
    CHECK(rm_special_expint_en_u(2u, x, &o, NULL) == 0);
    CHECK(rm_special_expint_en(2u, 2.0, &plain, NULL) == 0 && same64(o.value, plain));
    CHECK(rm_special_polygamma_u(2u, x, &o, NULL) == 0);
    CHECK(rm_special_polygamma(2u, 2.0, &plain, NULL) == 0 && same64(o.value, plain));
    CHECK(rm_special_beta_inc_u(a, b, p, &o, NULL) == 0);
    CHECK(rm_special_beta_inc(2.0, 3.0, 0.4, &plain, NULL) == 0 && same64(o.value, plain));
    CHECK(rm_special_binomial_cdf_u(k, n, p, &o, NULL) == 0 && o.std_dev > 0.0);
    CHECK(rm_special_binomial_cdf(3.0, 10.0, 0.4, &plain, NULL) == 0 && same64(o.value, plain));
    CHECK(rm_special_struve_h0_u(x, &o, NULL) == 0);
    CHECK(rm_special_struve_h0_u(x, &o2, NULL) == 0 && same_out(&o, &o2));
    CHECK(rm_special_struve_l1_u_f32(x32, &o32, NULL) == 0);
}

/* Errors: the reason is named and the output is not written. */
static void errors(void)
{
    static const double sds[] = {-1.0, INFINITY, NAN};
    size_t i;
    rm_special_error_detail d;
    rm_measured_out o;
    rm_measured_out ref;
    rm_measured_out_f32 o32;
    rm_measured_out_f32 ref32;
    rm_measured bad = {2.0, 0.1};
    rm_measured good = {3.0, 0.1};
    rm_measured_f32 zero32 = {0.0f, 0.1f};
    memset(&o, 0xAB, sizeof o);
    ref = o;
    memset(&o32, 0xAB, sizeof o32);
    ref32 = o32;
    for (i = 0; i < 3; i++) {
        int32_t s;
        bad.std_dev = sds[i];
        s = rm_special_beta_u(good, bad, &o, &d);
        CHECK(rm_special_error_kind(s) == RM_SPECIAL_INVALID_INPUT && s == 1 + 256 * 2);
        CHECK(strcmp(d.field, "std_dev") == 0 && d.code == s);
        CHECK(same_bytes(&o, &ref, sizeof o));
    }
    bad.std_dev = 0.1;
    bad.value = -1.0; /* a pole of gamma */
    CHECK(rm_special_gamma_u(bad, &o, &d) != 0);
    CHECK(same_bytes(&o, &ref, sizeof o));
    CHECK(rm_special_gamma_u_f32(zero32, &o32, &d) != 0);
    CHECK(same_bytes(&o32, &ref32, sizeof o32));
    /* null out gives kind 4 at position n + 1 */
    CHECK(rm_special_beta_u(good, good, NULL, &d) == RM_SPECIAL_NULL_POINTER + 256 * 3);
    /* a count has no deviation */
    {
        rm_measured k = {3.0, 0.5};
        rm_measured n = {10.0, 0.0};
        rm_measured p = {0.4, 0.0};
        int32_t s = rm_special_binomial_cdf_u(k, n, p, &o, &d);
        CHECK(s == 1 + 256 * 1 && strcmp(d.field, "std_dev") == 0);
        CHECK(same_bytes(&o, &ref, sizeof o));
    }
}

/* Near limit: status 0, the value is valid, and the note equals propagation. */
static void warnings(void)
{
    rm_measured in = {0.99, 0.006};
    rm_measured_out u;
    rm_measured_out p;
    CHECK(rm_special_erf_inv_u(in, &u, NULL) == 0);
    CHECK(rm_special_erf_inv_propagate(&in, NULL, &p, NULL, NULL) == 0);
    CHECK(same_out(&u, &p));
    CHECK((u.note & 255) == RM_SPECIAL_NOTE_NEAR_LIMIT && (u.note >> 8) == 1);
    CHECK(isfinite(u.value) && isfinite(u.std_dev));
    CHECK(strncmp(rm_special_note_text(u.note), "near_limit", 10) == 0);
}

/* Reference rows: erf nominal bits equal the plain call, std_dev is |derivative| * sd. */
static void reference(const char *path)
{
    FILE *f = fopen(path, "r");
    char line[1024];
    int rows = 0;
    CHECK(f != NULL);
    if (f == NULL) {
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *end = NULL;
        double x;
        double d;
        rm_measured in = {0, 0};
        rm_measured_out u;
        double plain;
        if (strncmp(line, "erf\t", 4) != 0) {
            continue;
        }
        x = strtod(line + 4, &end);
        (void)strtod(end, &end); /* the value column */
        d = strtod(end, &end);
        in.value = x;
        in.std_dev = 1e-3;
        CHECK(rm_special_erf(x, &plain, NULL) == 0);
        CHECK(rm_special_erf_u(in, &u, NULL) == 0 && same64(u.value, plain));
        CHECK(fabs(u.std_dev - fabs(d) * 1e-3) <= 1e-6 * fabs(d) * 1e-3 + 1e-300);
        rows++;
    }
    fclose(f);
    CHECK(rows > 0);
}

static void *worker(void *arg)
{
    int i;
    int *bad = arg;
    for (i = 0; i < 2000; i++) {
        rm_measured in = {1.0 + i * 0.001, 0.01};
        rm_measured_out u;
        rm_measured_out p;
        double plain;
        if (rm_special_gamma_u(in, &u, NULL) != 0
            || rm_special_gamma_propagate(&in, NULL, &p, NULL, NULL) != 0
            || rm_special_gamma(in.value, &plain, NULL) != 0
            || !same_out(&u, &p) || !same64(u.value, plain)) {
            *bad = 1;
        }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; i++) {
        CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        CHECK(bad[i] == 0);
    }
}

int main(int argc, char **argv)
{
    one_input();
    two_inputs();
    shapes();
    errors();
    warnings();
    if (argc > 1) {
        reference(argv[1]);
    }
    threads();
    if (failures != 0) {
        return 1;
    }
    printf("measured ok\n");
    return 0;
}
