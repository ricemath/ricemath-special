/* Included by harness.c: the fixed gate builds and lints this document check. */
static int docs_example(HMODULE library, char output[4][160]) {
    static const struct {
        const char *procedure;
        const char *formula;
        double args[3];
    } examples[] = {
        {"xll_gamma", "SPECIAL.GAMMA(4.5)", {4.5, 0.0, 0.0}},
        {"xll_erf", "SPECIAL.ERF(0.5)", {0.5, 0.0, 0.0}},
        {"xll_beta_inc", "SPECIAL.BETA_INC(2.5, 3.5, 0.4)", {2.5, 3.5, 0.4}},
        {"xll_gamma", "SPECIAL.GAMMA(0)", {0.0, 0.0, 0.0}}
    };
    for (unsigned i = 0; i < 4; ++i) {
        unsigned index = 0;
        while (index < sizeof(entries) / sizeof(entries[0]) &&
               strcmp(entries[index].procedure, examples[i].procedure) != 0) { ++index; }
        if (index == sizeof(entries) / sizeof(entries[0])) { return 0; }
        const XLOPER12 *value = invoke(library, index, examples[i].args);
        if (value == NULL) { return 0; }
        int length = 0;
        if (i < 3 && value->xltype == xltypeNum) {
            length = snprintf(output[i], 160, "%s = %.12g", examples[i].formula, value->val.num);
        } else if (i == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            length = snprintf(output[i], 160, "%s = #NUM!", examples[i].formula);
        } else { return 0; }
        if (length < 0 || length >= 160) { return 0; }
        (void)puts(output[i]);
    }
    return 1;
}

static int docs_difference(unsigned line, const char *expected, const char *found) {
    (void)printf("XLL docs line %u: expected [%s], found [%s]\n", line, expected, found);
    return 0;
}

static int docs_line(FILE *input, char line[1024], unsigned *number, const char *expected) {
    ++*number;
    if (fgets(line, 1024, input) == NULL) { return docs_difference(*number, expected, "<EOF>"); }
    line[strcspn(line, "\r\n")] = '\0';
    if (strcmp(line, expected) == 0) { return 1; }
    return docs_difference(*number, expected, line);
}

static int docs_block(FILE *input, unsigned *number, char output[4][160]) {
    char line[1024];
    if (docs_line(input, line, number, "```text") == 0) { return 0; }
    for (unsigned i = 0; i < 4; ++i) {
        if (docs_line(input, line, number, output[i]) == 0) { return 0; }
    }
    return docs_line(input, line, number, "```");
}

static void docs_inventory(const char *line, unsigned *found) {
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        char prefix[128];
        int length = snprintf(prefix, sizeof(prefix), "| `%s` |", entries[i].name);
        if (length > 0 && (size_t)length < sizeof(prefix) &&
            strncmp(line, prefix, (size_t)length) == 0) { ++found[i]; }
    }
}

static unsigned docs_prose(const char *line, unsigned *found) {
    static const char *const required[] = {
        "not signed", "**Unblock**", "SmartScreen", "**Owner steps**",
        "public reference", "MIT OR Apache-2.0", "No Microsoft Excel SDK file"
    };
    for (unsigned i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        if (strstr(line, required[i]) != NULL) { *found |= 1U << i; }
    }
    if (strstr(line, "TODO") != NULL) { (void)puts("XLL docs: unfinished text"); return 1; }
    return 0;
}

static unsigned check_docs(HMODULE library, const char *path) {
    char output[4][160];
    if (docs_example(library, output) == 0) {
        (void)puts("XLL docs: exported example call failed"); return 1;
    }
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL docs: cannot open %s\n", path); return 1; }
    unsigned found[sizeof(entries) / sizeof(entries[0])] = {0};
    unsigned blocks = 0;
    unsigned number = 0;
    unsigned differences = 0;
    unsigned prose = 0;
    char line[1024];
    while (fgets(line, sizeof(line), input) != NULL) {
        ++number;
        line[strcspn(line, "\r\n")] = '\0';
        docs_inventory(line, found);
        differences += docs_prose(line, &prose);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (docs_block(input, &number, output) == 0) { differences = 1; break; }
        }
    }
    if (ferror(input) != 0) { ++differences; }
    if (fclose(input) != 0) { ++differences; }
    if (blocks != 1) { (void)puts("XLL docs: expected one example marker"); ++differences; }
    if (prose != 127U) { (void)puts("XLL docs: missing install or declaration explanation"); ++differences; }
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (found[i] != 1) {
            (void)printf("XLL docs: expected one function row for %s, found %u\n", entries[i].name, found[i]);
            ++differences;
        }
    }
    return differences;
}
