/* Given the generated Voigt rows, when scalar and measured exports run,
 * then values and deviations satisfy the stored oracle bound. */
static int final_voigt_row(HMODULE library, char **fields, unsigned *seen) {
    const double args[4] = {strtod(fields[1], NULL), strtod(fields[2], NULL), strtod(fields[3], NULL), 0.0};
    const double expected = strtod(fields[5], NULL);
    const double bound = strtod(fields[8], NULL) * DBL_EPSILON * strtod(fields[7], NULL);
    if (strcmp(fields[0], "voigt_profile_u") != 0) {
        const unsigned index = find_plain(fields[0]);
        if (index == sizeof(entries) / sizeof(entries[0])) { return 0; }
        ++seen[index];
        return special_value(library, fields[0], args, expected, bound);
    }
    const unsigned index = find_measured(fields[0]);
    const double sd[3] = {0.01, 0.01 * fabs(args[1]), 0.01 * fabs(args[2])};
    const XLOPER12 *row = invoke_u(library, index, args, sd);
    double value = 0.0;
    return is_row(row) && rm_special_voigt_profile(args[0], args[1], args[2], &value, NULL) == 0 &&
           row->val.array.lparray[0].xltype == xltypeNum &&
           bits_equal(row->val.array.lparray[0].val.num, value) &&
           row->val.array.lparray[1].xltype == xltypeNum &&
           fabs(row->val.array.lparray[1].val.num - expected) <= bound;
}
static unsigned final_fields(char *line, char **fields) {
    char *context = NULL;
    unsigned count = 0;
    for (char *field = strtok_s(line, "\t\r\n", &context); field != NULL && count < 9;
         field = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = field; }
    return count;
}
static unsigned final_voigt(HMODULE library) {
    FILE *input = fopen("tests/data/faddeeva/faddeeva.tsv", "r");
    if (input == NULL) { return 1; }
    unsigned rows = 0;
    unsigned measured = 0;
    unsigned differences = 0;
    unsigned seen[sizeof(entries) / sizeof(entries[0])] = {0};
    char line[4096];
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line, "voigt_profile", 13) != 0) { continue; }
        char *fields[9] = {0};
        const unsigned count = final_fields(line, fields);
        ++rows;
        if (count == 9 && strcmp(fields[0], "voigt_profile_u") == 0) { ++measured; }
        if (count != 9 || final_voigt_row(library, fields, seen) == 0) {
            if (differences < 10) { (void)printf("XLL Voigt difference: %s\n", fields[0]); }
            ++differences;
        }
    }
    differences += (ferror(input) != 0 ? 1U : 0U) + (fclose(input) != 0 ? 1U : 0U);
    differences += integral_seen(seen, (unsigned)(sizeof(seen) / sizeof(seen[0]))) == 4 && measured > 0 ? 0U : 1U;
    (void)printf("XLL Voigt: %u rows, %u measured, %u differences\n", rows, measured, differences);
    return differences + (rows == 0 ? 1U : 0U);
}
/* Given whole-index exports, fractional, negative, overflowing and non-finite
 * arguments must be refused before conversion to the C unsigned index. */
static unsigned check_final(HMODULE library) {
    unsigned differences = final_voigt(library);
    static const char *const names[] = {"stieltjes_gamma", "zeta_zero"};
    const double invalid[] = {-1.0, 0.5, 4294967296.0, NAN, INFINITY, -INFINITY};
    for (unsigned i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        const unsigned index = find_plain(names[i]);
        if (index == sizeof(entries) / sizeof(entries[0])) { ++differences; continue; }
        for (unsigned j = 0; j < sizeof(invalid) / sizeof(invalid[0]); ++j) {
            const double args[4] = {invalid[j], 0.0, 0.0, 0.0};
            const XLOPER12 *value = invoke(library, index, args);
            if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { ++differences; }
        }
    }
    return differences;
}
