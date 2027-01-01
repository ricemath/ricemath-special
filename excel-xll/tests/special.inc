/* Given generated special-function data, when an exported worksheet call runs,
 * then its value meets the reference bound and its status agrees with the C ABI. */
static unsigned special_seen[sizeof(entries) / sizeof(entries[0])];
static int special_value(HMODULE library, const char *name, const double *args, double expected, double bound) {
    const unsigned index = find_plain(name);
    if (index == sizeof(entries) / sizeof(entries[0])) { return 0; }
    double value = 0.0;
    const int32_t code = entries[index].core(args, &value);
    const XLOPER12 *actual = invoke(library, index, args);
    if (actual == NULL) { return 0; }
    if (code != 0) {
        const int32_t kind = rm_special_error_kind(code);
        return actual->xltype == xltypeErr && actual->val.err ==
               (kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue);
    }
    ++special_seen[index];
    return actual->xltype == xltypeNum && same_bits(value, actual->val.num) &&
           fabs(actual->val.num - expected) <= bound;
}
static double special_bound(const char *name, unsigned format, double x, double expected) {
    if (format == 0) { return 1e-13 * fabs(expected); }
    if (strcmp(name, "gram_point") == 0) { return 1e-8; }
    return x < 1e4 ? 1e-9 : 5e-8;
}
static unsigned special_table(HMODULE library, const char *path, unsigned format) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL special: missing %s\n", path); return 1; }
    unsigned rows = 0;
    unsigned differences = 0;
    char line[4096];
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        const size_t end = strcspn(line, "\r\n");
        if (end < sizeof(line)) { line[end] = '\0'; }
        char *fields[8] = {0};
        const unsigned count = integral_fields(line, fields);
        if (count != 7 || find_plain(fields[0]) == sizeof(entries) / sizeof(entries[0])) { continue; }
        const double args[4] = {strtod(fields[1], NULL), strtod(fields[2], NULL), strtod(fields[3], NULL),
                          strtod(fields[4], NULL)};
        const double expected = strtod(fields[5], NULL);
        const double bound = special_bound(fields[0], format, args[0], expected);
        ++rows;
        if (special_value(library, fields[0], args, expected, bound) == 0) {
            if (differences < 10) { (void)printf("XLL special difference: %s %s\n", fields[0], fields[1]); }
            ++differences;
        }
    }
    differences += (ferror(input) != 0 ? 1U : 0U) + (fclose(input) != 0 ? 1U : 0U);
    (void)printf("XLL special %s: %u rows, %u differences\n", path, rows, differences);
    return differences + (rows == 0 ? 1U : 0U);
}
static unsigned special_points(HMODULE library, const char *name, char *points, unsigned *rows) {
    unsigned differences = 0;
    char *context = NULL;
    for (char *point = strtok_s(points, ";\r\n", &context); point != NULL;
         point = strtok_s(NULL, ";\r\n", &context)) {
        double numbers[5] = {0};
        const unsigned count = split_numbers(point, ",", numbers, 5);
        ++*rows;
        const double bound = strcmp(name, "ln_hyp1f1") == 0 ? 1e-11 * fmax(1.0, fabs(numbers[3])) :
                             (numbers[4] > 0.5 ? 1e-10 : 1e-13) * fabs(numbers[3]);
        if ((count != 4 && count != 5) || special_value(library, name, numbers, numbers[3], bound) == 0) {
            if (differences < 10) { (void)printf("XLL special packed difference: %s %.8g\n", name, numbers[0]); }
            ++differences;
        }
    }
    return differences;
}
static unsigned special_packed(HMODULE library, const char *path) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL special: missing %s\n", path); return 1; }
    char line[16384];
    unsigned rows = 0;
    unsigned differences = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#') { continue; }
        char *tab = strchr(line, '\t');
        if (tab == NULL) { ++differences; continue; }
        *tab = '\0';
        if (find_plain(line) == sizeof(entries) / sizeof(entries[0])) { continue; }
        differences += special_points(library, line, tab + 1, &rows);
    }
    differences += (ferror(input) != 0 ? 1U : 0U) + (fclose(input) != 0 ? 1U : 0U);
    (void)printf("XLL special %s: %u rows, %u differences\n", path, rows, differences);
    return differences + (rows == 0 ? 1U : 0U);
}
static unsigned check_special(HMODULE library) {
    unsigned differences = special_table(library, "tests/data/hyp2f1/hyp2f1_core.tsv", 0) +
        special_table(library, "tests/data/zeta_complex/zeta_complex.tsv", 1) +
        special_packed(library, "tests/data/hyp1f1/hyp1f1.tsv") +
        special_packed(library, "tests/data/hyperu/hyperu.tsv");
    static const char *const names[] = {"hyp1f1", "hyp1f1_regularized", "hyperu", "hyp2f1",
                                       "hyp2f1_regularized", "hardy_z", "gram_point", "ln_hyp1f1",
                                       "riemann_siegel_theta", "stieltjes_gamma", "zeta_zero"};
    for (unsigned i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        const unsigned index = find_plain(names[i]);
        if (index == sizeof(entries) / sizeof(entries[0]) || special_seen[index] == 0) {
            (void)printf("XLL special: no successful reference rows for %s\n", names[i]);
            ++differences;
        }
    }
    return differences;
}
