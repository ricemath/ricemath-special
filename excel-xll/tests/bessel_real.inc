/* Given the common real-order Bessel tables, replay the scalar UDFs with the Rust bounds. */
static int bessel_real_value(HMODULE library, const char *name, double nu, double x,
                             double want, int jy) {
    XLOPER12 value = {0};
    if (reference_scalar(library, name, nu, x, &value) == 0) { return 0; }
    const double distance = fabs(nu - round(nu));
    const int whole = distance < 1e-12;
    if (value.xltype == xltypeErr) {
        return jy != 0 && value.val.err == xlerrNum && whole == 0 &&
               !(distance >= 0.25 && x <= 1.5 * sqrt(fabs(nu) + 1.0));
    }
    if (value.xltype != xltypeNum) { return 0; }
    const int transition = fabs(nu) >= 1.0 && x >= 0.5 * fabs(nu) && x <= 2.0 * fabs(nu);
    double bound = jy != 0 ? 2.2e-15 : 5e-15;
    if (transition != 0) { bound = 1e-13; }
    if (jy != 0 && whole != 0) { bound = 1e-14; }
    return fabs(value.val.num - want) <= bound * fabs(want) ||
           (jy != 0 && fabs(value.val.num - want) <= 1e-15);
}
static const char *const bessel_real_names[] = {"bessel_j_nu", "bessel_y_nu", "bessel_i_nu",
    "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled"};
static unsigned bessel_real_row(HMODULE library, char *line, unsigned offset, unsigned *rows) {
    char *fields[7] = {0};
    char *context = NULL;
    unsigned count = 0;
    unsigned differences = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && count < 7;
         part = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = part; }
    if (count != (offset == 0 ? 5U : 7U)) { return 1; }
    const double nu = strtod(fields[1], NULL);
    const double x = strtod(fields[2], NULL);
    for (unsigned i = 3; i < count; ++i) {
        if (strcmp(fields[i], "-") == 0) { continue; }
        ++*rows;
        if (bessel_real_value(library, bessel_real_names[offset + i - 3], nu, x,
                              strtod(fields[i], NULL), offset == 0) == 0) { ++differences; }
    }
    return differences;
}
static unsigned bessel_real_file(HMODULE library, const char *path, unsigned offset) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { return 1; }
    char line[1024] = {0};
    unsigned rows = 0;
    unsigned differences = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line, "bessel_", 7) == 0) {
            differences += bessel_real_row(library, line, offset, &rows);
        }
    }
    differences += (ferror(input) != 0 ? 1U : 0U) + (fclose(input) != 0 ? 1U : 0U);
    /* Given an invalid order, each UDF returns the usual Excel numeric error. */
    const unsigned end = offset == 0 ? 2U : 6U;
    for (unsigned i = offset; i < end; ++i) {
        XLOPER12 value = {0};
        if (reference_scalar(library, bessel_real_names[i], 201.0, 1.0, &value) == 0 ||
            value.xltype != xltypeErr || value.val.err != xlerrNum) { ++differences; }
    }
    (void)printf("XLL real-order Bessel: %u rows, %u differences\n", rows, differences);
    return rows > 800 ? differences : differences + 1;
}
