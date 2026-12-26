/* Included by harness.c: replay of the Airy and Bessel reference files (read in place, f64 rows) through the UDFs.
 * Bound of each row: |y - o| <= k * eps * scale, and the peer value within max(bound, tolerance * scale). */
static int reference_scalar(HMODULE library, const char *name, double n, double x, XLOPER12 *copy) {
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(entries[i].procedure + 4, name) != 0) { continue; }
        const double args[3] = {entries[i].arity == 2 ? n : x, x, 0.0};
        const XLOPER12 *actual = invoke(library, i, args);
        if (actual == NULL) { return 0; }
        *copy = *actual;
        return 1;
    }
    return 0;
}
/* The list functions: take one cell (the first of airy, the last of a zeros or fill column). */
static int reference_list(HMODULE library, const char *name, double n, double x, XLOPER12 *copy) {
    for (unsigned i = 0; i < sizeof(lentries) / sizeof(lentries[0]); ++i) {
        if (strcmp(lentries[i].procedure + 4, name) != 0) { continue; }
        const double args[2] = {x, n + 1.0};
        const XLOPER12 *actual = invoke_list(library, i, args);
        if (actual == NULL) { return 0; }
        if (actual->xltype != xltypeMulti) { *copy = *actual; return 1; }
        const int32_t cells = actual->val.array.rows * actual->val.array.columns;
        *copy = actual->val.array.lparray[lentries[i].kind == 0 ? 0 : cells - 1];
        return 1;
    }
    return 0;
}
static int reference_row(HMODULE library, char **fields, int has_order, double tolerance, unsigned *skipped) {
    const char *name = fields[0];
    const double n = has_order != 0 ? strtod(fields[1], NULL) : 0.0;
    const unsigned at = has_order != 0 ? 2U : 1U;
    const double x = strtod(fields[at], NULL);
    XLOPER12 actual = {0};
    if (strcmp(name, "bessel_jn") == 0 || strcmp(name, "bessel_yn") == 0 || strcmp(name, "bessel_in") == 0 ||
        strcmp(name, "bessel_ine") == 0 || strcmp(name, "bessel_kn") == 0 || strcmp(name, "bessel_kne") == 0) {
        ++*skipped;
        return 1;
    }
    const char *tail = name + strlen(name) - 5;
    const int is_list = strcmp(name, "airy") == 0 || strcmp(name, "airy_scaled") == 0 ||
                        (strlen(name) > 6 && (strcmp(tail, "zeros") == 0 || strcmp(tail, "_fill") == 0));
    if (is_list != 0 && n + 1.0 > (double)LIST_CAPACITY) { ++*skipped; return 1; }
    const int found = is_list != 0 ? reference_list(library, name, n, x, &actual)
                                   : reference_scalar(library, name, n, x, &actual);
    if (found == 0) { return 0; }
    if (strcmp(fields[at + 1], "-") != 0) { return actual.xltype == xltypeErr && actual.val.err == xlerrNum; }
    if (actual.xltype != xltypeNum) { return 0; }
    const double expected = strtod(fields[at + 2], NULL);
    const double peer = strtod(fields[at + 3], NULL);
    const double scale = strtod(fields[at + 4], NULL);
    const double bound = strtod(fields[at + 5], NULL) * 2.220446049250313e-16 * scale;
    const int near_o = fabs(actual.val.num - expected) <= bound;
    const int near_peer = isnan(peer) != 0 || fabs(actual.val.num - peer) <= fmax(bound, tolerance * scale);
    return near_o != 0 && near_peer != 0;
}
static unsigned reference_line(HMODULE library, char *line, int has_order, double tolerance, unsigned *skipped) {
    char *fields[8] = {0};
    unsigned count = 0;
    char *context = NULL;
    for (char *part = strtok_s(line, "\t", &context); part != NULL && count < 8; part = strtok_s(NULL, "\t", &context)) {
        fields[count++] = part;
    }
    if (count != (has_order != 0 ? 8U : 7U)) { return 1; }
    if (reference_row(library, fields, has_order, tolerance, skipped) != 0) { return 0; }
    (void)printf("XLL reference difference: %s %s %s\n", fields[0], fields[1], fields[2]);
    return 1;
}
static int reference_header(unsigned *header) {
    if (*header != 0) { return 0; }
    *header = 1;
    return 1;
}
static unsigned reference_file(HMODULE library, const char *path, int has_order, double tolerance) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL reference: missing file %s\n", path); return 1; }
    char line[1024] = {0};
    unsigned rows = 0;
    unsigned skipped = 0;
    unsigned differences = 0;
    unsigned header = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#' || reference_header(&header) != 0) { continue; }
        char *end = strpbrk(line, "\r\n");
        if (end != NULL) { *end = '\0'; }
        ++rows;
        differences += reference_line(library, line, has_order, tolerance, &skipped);
    }
    differences += (ferror(input) != 0 ? 1U : 0U) + (fclose(input) != 0 ? 1U : 0U);
    (void)printf("XLL reference %s: %u rows, %u skipped, %u differences\n", path, rows, skipped, differences);
    return rows > 150 ? differences : differences + 1;
}
static unsigned check_reference(HMODULE library) {
    return reference_file(library, "tests/data/airy/airy.tsv", 0, 1e-8) +
           reference_file(library, "tests/data/bessel/bessel.tsv", 1, 1e-9);
}
