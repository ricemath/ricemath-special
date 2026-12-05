/* Standalone parser regression test. The Windows replay is in harness.c. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int decode_bits(const char *field, double *value) {
    if (strlen(field) != 16 || strspn(field, "0123456789abcdef") != 16) { return 0; }
    char *end = NULL;
    uint64_t bits = strtoull(field, &end, 16);
    if (end == NULL || *end != '\0') { return 0; }
    (void)memcpy(value, &bits, sizeof(bits));
    return 1;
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

int main(void) {
    /* Given replay records, parsing accepts the exact format and rejects malformed fields. */
    char valid[] = "R\tf64\terf\tformat\t-\t0\t-\t-\r\n";
    char single[] = "R\tf32\terf\tformat\t-\t0\t-\t-\n";
    char extra[] = "R\tf64\terf\tformat\t-\t0\t-\t-\t\n";
    char empty[] = "R\tf64\terf\tformat\t-\t\t-\t-\n";
    char short_row[] = "R\tf64\terf\n";
    char bad_type[] = "R\tf16\terf\tformat\t-\t0\t-\t-\n";
    char *fields[8] = {0};
    if (parse_fields(valid, fields) == 0 || strcmp(fields[2], "erf") != 0 ||
        parse_fields(single, fields) == 0 || parse_fields(extra, fields) != 0 ||
        parse_fields(empty, fields) != 0 || parse_fields(short_row, fields) != 0 ||
        parse_fields(bad_type, fields) != 0) { return 1; }

    /* Given encoded bits, decoding preserves every bit and rejects invalid encodings. */
    const uint64_t expected = UINT64_C(0x8000000000000000);
    uint64_t actual = 0;
    double value = 0.0;
    if (decode_bits("8000000000000000", &value) == 0) { return 1; }
    (void)memcpy(&actual, &value, sizeof(actual));
    if (actual != expected || decode_bits("-", &value) != 0 ||
        decode_bits("000000000000000", &value) != 0 ||
        decode_bits("00000000000000000", &value) != 0 ||
        decode_bits("000000000000000g", &value) != 0) { return 1; }

    /* Given the terminator, validation requires an exact count and a single END record. */
    if (valid_end("END 1\r\n", 1, 0) == 0 || valid_end("END 0\n", 0, 0) == 0 ||
        valid_end("END +1\n", 1, 0) != 0 || valid_end("END  1\n", 1, 0) != 0 ||
        valid_end("END 1\n", 1, 1) != 0 || valid_end("END 2\n", 1, 0) != 0 ||
        valid_end("END 1x\n", 1, 0) != 0) { return 1; }
    (void)puts("XLL replay parser: ok");
    return 0;
}
