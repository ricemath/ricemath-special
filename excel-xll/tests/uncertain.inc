/* Included by harness.c: the fixed gate compiles only harness.c.
 * Given each _U function and tests/data/uncertain_reference.tsv, the value has the bits of the plain
 * call and std_dev follows the reference slopes. Other checks: empty and refused deviations. */
typedef XLOPER12 * (WINAPI *measured2_udf)(double, double);
typedef XLOPER12 * (WINAPI *measured4_udf)(double, double, double, double);
typedef XLOPER12 * (WINAPI *measured6_udf)(double, double, double, double, double, double);
static const XLOPER12 *invoke_u(HMODULE library, unsigned index, const double *args, const double *deviations) {
    FARPROC address = GetProcAddress(library, uentries[index].procedure);
    if (address == NULL) { return NULL; }
    switch (uentries[index].inputs) {
        case 1: return ((measured2_udf)(void (*)(void))address)(args[0], deviations[0]);
        case 2: return ((measured4_udf)(void (*)(void))address)(args[0], args[1], deviations[0], deviations[1]);
        default:
            return ((measured6_udf)(void (*)(void))address)(args[0], args[1], args[2], deviations[0], deviations[1],
                                                           deviations[2]);
    }
}
static int is_row(const XLOPER12 *row) {
    return row != NULL && row->xltype == xltypeMulti && row->val.array.rows == 1 && row->val.array.columns == 3 &&
           row->val.array.lparray[2].xltype == xltypeStr;
}
static int note_starts(const XLOPER12 *row, const char *prefix) {
    const XCHAR *note = row->val.array.lparray[2].val.str;
    size_t length = strlen(prefix);
    if (note[0] < length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (note[i + 1] != (XCHAR)(unsigned char)prefix[i]) { return 0; }
    }
    return 1;
}
static int is_error_row(const XLOPER12 *row, int32_t error, const char *prefix) {
    return is_row(row) && row->val.array.lparray[0].xltype == xltypeErr && row->val.array.lparray[0].val.err == error &&
           row->val.array.lparray[1].xltype == xltypeErr && row->val.array.lparray[1].val.err == error &&
           note_starts(row, prefix);
}
static unsigned find_plain(const char *procedure_suffix) {
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(entries[i].procedure + 4, procedure_suffix) == 0) { return i; }
    }
    return (unsigned)(sizeof(entries) / sizeof(entries[0]));
}
static unsigned find_measured(const char *name) {
    for (unsigned i = 0; i < sizeof(uentries) / sizeof(uentries[0]); ++i) {
        if (strcmp(uentries[i].procedure + 4, name) == 0) { return i; }
    }
    return (unsigned)(sizeof(uentries) / sizeof(uentries[0]));
}
static unsigned split_numbers(char *text, const char *separator, double *values, unsigned limit) {
    unsigned count = 0;
    char *context = NULL;
    for (char *part = strtok_s(text, separator, &context); part != NULL && count < limit;
         part = strtok_s(NULL, separator, &context)) {
        values[count] = strcmp(part, "-") == 0 ? (double)NAN : strtod(part, NULL);
        ++count;
    }
    return count;
}
/* One reference row: name, inputs a|b|c, value, slopes g|g|g (- for an exact input). */
static int check_reference_row(HMODULE library, char *line) {
    char *fields[4] = {line, NULL, NULL, NULL};
    for (unsigned i = 1; i < 4; ++i) {
        char *tab = strchr(fields[i - 1], '\t');
        if (tab == NULL) { return 0; }
        *tab = '\0';
        fields[i] = tab + 1;
    }
    fields[3][strcspn(fields[3], "\r\n")] = '\0';
    size_t name_length = strlen(fields[0]);
    if (name_length < 3 || strcmp(fields[0] + name_length - 2, "_u") != 0) { return 1; }
    const unsigned index = find_measured(fields[0]);
    char base[64] = "";
    (void)snprintf(base, sizeof(base), "%.*s", (int)(name_length - 2), fields[0]);
    const unsigned plain = find_plain(base);
    if (index == sizeof(uentries) / sizeof(uentries[0]) || plain == sizeof(entries) / sizeof(entries[0])) { return 0; }
    double args[3] = {0};
    double slopes[3] = {0};
    double deviations[3] = {0};
    double reference = 0.0;
    const unsigned count = split_numbers(fields[1], "|", args, 3);
    if (count != split_numbers(fields[3], "|", slopes, 3) || count != uentries[index].inputs) { return 0; }
    reference = strtod(fields[2], NULL);
    double sum = 0.0;
    for (unsigned i = 0; i < count; ++i) {
        deviations[i] = isnan(slopes[i]) ? 0.0 : 0.01;
        sum += isnan(slopes[i]) ? 0.0 : (slopes[i] * 0.01) * (slopes[i] * 0.01);
    }
    double plain_value = 0.0;
    if (entries[plain].core(args, &plain_value) != 0) { return 0; }
    const XLOPER12 *row = invoke_u(library, index, args, deviations);
    if (!is_row(row) || row->val.array.lparray[0].xltype != xltypeNum || row->val.array.lparray[1].xltype != xltypeNum) {
        return 0;
    }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    (void)memcpy(&actual_bits, &row->val.array.lparray[0].val.num, sizeof(actual_bits));
    (void)memcpy(&expected_bits, &plain_value, sizeof(expected_bits));
    const double value = row->val.array.lparray[0].val.num;
    const double expected_sd = sqrt(sum);
    const int value_ok = actual_bits == expected_bits &&
                         (fabs(value - reference) <= 1e-9 * fabs(reference) || fabs(reference) < 1e-300);
    /* A row with a near_limit note may add the seam width; only a clean row is compared. */
    const int clean = row->val.array.lparray[2].val.str[0] == 0;
    const int sd_ok = clean ? fabs(row->val.array.lparray[1].val.num - expected_sd) <= 1e-8 * expected_sd + 1e-300
                            : note_starts(row, "near_limit: ");
    return value_ok && sd_ok;
}
static unsigned check_uncertain(HMODULE library, const char *path) {
    unsigned differences = 0;
    unsigned rows = 0;
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL uncertain: missing %s\n", path); return 1; }
    char line[4096];
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#' || line[0] == '\n' || line[0] == '\r') { continue; }
        ++rows;
        if (check_reference_row(library, line) == 0) {
            if (differences < 10) { (void)printf("XLL uncertain difference at row %u\n", rows); }
            ++differences;
        }
    }
    (void)fclose(input);
    const unsigned erf = find_measured("erf_u");
    const double args[3] = {0.5, 0.0, 0.0};
    const double none[3] = {0.0, 0.0, 0.0};
    const double negative[3] = {-1.0, 0.0, 0.0};
    const double wide[3] = {0.01, 0.0, 0.0};
    double plain_value = 0.0;
    check(erf < sizeof(uentries) / sizeof(uentries[0]) && entries[find_plain("erf")].core(args, &plain_value) == 0);
    /* An empty cell reaches the XLL as 0: an exact input has std_dev 0 and an empty note. */
    const XLOPER12 *exact = invoke_u(library, erf, args, none);
    check(is_row(exact) && exact->val.array.lparray[1].val.num == 0.0 && exact->val.array.lparray[2].val.str[0] == 0);
    /* A refused call shows the error for bad input and the reason in the note cell. */
    check(is_error_row(invoke_u(library, erf, args, negative), xlerrNum, "std_dev"));
    const double bad[3] = {NAN, 0.0, 0.0};
    check(is_error_row(invoke_u(library, erf, bad, none), xlerrNum, "x"));
    /* A nominal value near its limit gives the result and the near_limit warning. */
    const double near_one[3] = {0.99, 0.0, 0.0};
    const XLOPER12 *warned = invoke_u(library, find_measured("erf_inv_u"), near_one, wide);
    check(is_row(warned) && warned->val.array.lparray[1].val.num > 0.0 && note_starts(warned, "near_limit: x"));
    /* The order of polygamma has no deviation: a nonzero one is refused, a zero one is accepted. */
    const unsigned polygamma = find_measured("polygamma_u");
    const double order_args[3] = {1.0, 2.0, 0.0};
    const double order_sd[3] = {0.5, 0.1, 0.0};
    const double order_exact[3] = {0.0, 0.1, 0.0};
    check(is_error_row(invoke_u(library, polygamma, order_args, order_sd), xlerrNum, "std_dev"));
    const XLOPER12 *ordered = invoke_u(library, polygamma, order_args, order_exact);
    check(is_row(ordered) && ordered->val.array.lparray[1].val.num > 0.0);
    (void)printf("XLL uncertain: %u reference rows, %u differences\n", rows, differences);
    return differences;
}
