/* Included by harness.c so the existing gate builds and lints the replay. */
static int decode_bits(const char *field, double *value) {
    if (strlen(field) != 16 || strspn(field, "0123456789abcdef") != 16) { return 0; }
    char *end = NULL;
    uint64_t bits = strtoull(field, &end, 16);
    if (end == NULL || *end != '\0') { return 0; }
    (void)memcpy(value, &bits, sizeof(bits));
    return 1;
}
static int replay_row(HMODULE library, char **fields, unsigned *skipped) {
    unsigned index = 0;
    while (index < sizeof(entries) / sizeof(entries[0]) &&
           strcmp(entries[index].procedure + 4, fields[2]) != 0) { ++index; }
    if (index == sizeof(entries) / sizeof(entries[0])) { ++*skipped; return 1; }
    double args[3] = {0};
    char *context = NULL;
    const char *arg = strtok_s(fields[4], ",", &context);
    unsigned count = 0;
    while (arg != NULL && count < 3) {
        if (decode_bits(arg, &args[count]) == 0) { return 0; }
        ++count;
        arg = strtok_s(NULL, ",", &context);
    }
    if (arg != NULL || count != entries[index].arity) { return 0; }
    char *end = NULL;
    unsigned long long status = strtoull(fields[5], &end, 10);
    if (end == NULL || *end != '\0' || status > INT32_MAX) { return 0; }
    const XLOPER12 *actual = invoke(library, index, args);
    if (actual == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = rm_special_error_kind((int32_t)status);
        int32_t error = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
        return strcmp(fields[6], "-") == 0 && actual->xltype == xltypeErr && actual->val.err == error;
    }
    double expected = 0.0;
    if (decode_bits(fields[6], &expected) == 0 || actual->xltype != xltypeNum) { return 0; }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    (void)memcpy(&actual_bits, &actual->val.num, sizeof(actual_bits));
    (void)memcpy(&expected_bits, &expected, sizeof(expected_bits));
    return actual_bits == expected_bits;
}
static int parse_fields(char *line, char **fields) {
    line[strcspn(line, "\r\n")] = '\0';
    fields[0] = line;
    for (unsigned i = 1; i < 8; ++i) {
        char *tab = strchr(fields[i - 1], '\t');
        if (tab == NULL || tab == fields[i - 1]) { return 0; }
        *tab = '\0';
        fields[i] = tab + 1;
    }
    return fields[7][0] != '\0' && strchr(fields[7], '\t') == NULL && strcmp(fields[0], "R") == 0 &&
           (strcmp(fields[1], "f64") == 0 || strcmp(fields[1], "f32") == 0);
}
static int valid_end(const char *line, unsigned rows, unsigned ended) {
    char *end = NULL;
    unsigned long total = strtoul(line + 4, &end, 10);
    return ended == 0 && line[4] >= '0' && line[4] <= '9' && total == rows && end != NULL && end != line + 4 &&
           strspn(end, "\r\n") == strlen(end);
}
static void report_difference(char **fields, unsigned differences) {
    if (differences < 10) { (void)printf("XLL difference: %s %s\n", fields[2], fields[3]); }
}
static unsigned replay(HMODULE library, const char *path) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL replay: missing results file %s\n", path); return 1; }
    char line[4096];
    unsigned rows = 0;
    unsigned replayed = 0;
    unsigned skipped = 0;
    unsigned differences = 0;
    unsigned ended = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            if (valid_end(line, rows, ended) == 0) { ++differences; }
            ended = 1;
            continue;
        }
        char *fields[8] = {0};
        if (ended != 0 || parse_fields(line, fields) == 0) { ++differences; continue; }
        ++rows;
        if (strcmp(fields[1], "f32") == 0) { continue; }
        unsigned before = skipped;
        if (replay_row(library, fields, &skipped) == 0) {
            report_difference(fields, differences);
            ++differences;
        }
        if (before == skipped) { ++replayed; }
    }
    if (ended == 0 || rows == 0 || ferror(input) != 0) { ++differences; }
    if (fclose(input) != 0) { ++differences; }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total R lines, %u differences\n",
                 replayed, skipped, rows, differences);
    return differences;
}
