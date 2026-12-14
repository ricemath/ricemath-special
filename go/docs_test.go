package special

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
}

// Given marked examples, when the document is checked, then code and output match exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDocument(t)
	data, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	examples := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n((?:.*?\n)?)\}`).FindAllStringSubmatch(string(data), -1)
	blocks := regexp.MustCompile("(?ms)^```go\n((?:.*?\n)?)```$").FindAllStringSubmatch(doc, -1)
	var output strings.Builder
	marked := 0
	for _, example := range examples {
		_, body, ok := strings.Cut(example[2], "// docs:start\n")
		if !ok {
			continue
		}
		code, _, ok := strings.Cut(body, "// docs:end")
		if !ok {
			t.Fatalf("%s: missing docs:end", example[1])
		}
		code = unindentExample(code)
		found := false
		for _, block := range blocks {
			if block[1] == code {
				found = true
			}
		}
		if !found {
			t.Errorf("docs/go.md: missing exact Go block for %s", example[1])
		}
		output.WriteString(markedExampleOutput(t, example[1], example[2]))
		marked++
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	actual, _, ok := strings.Cut(after, "```")
	if !ok {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	compareDocOutput(t, actual, output.String(), strings.Count(before+marker, "\n")+1)
}

func markedExampleOutput(t *testing.T, name, body string) string {
	t.Helper()
	_, expected, ok := strings.Cut(body, "// Output:\n")
	if !ok {
		t.Fatalf("%s: missing Output block", name)
	}
	var output strings.Builder
	for _, line := range strings.Split(strings.TrimSpace(expected), "\n") {
		text, ok := strings.CutPrefix(strings.TrimSpace(line), "// ")
		if !ok {
			t.Fatalf("%s: invalid output line %q", name, line)
		}
		output.WriteString(text + "\n")
	}
	return output.String()
}

func unindentExample(code string) string {
	lines := strings.Split(strings.TrimRight(code, "\t \n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	return strings.Join(lines, "\n") + "\n"
}

func compareDocOutput(t interface {
	Helper()
	Errorf(string, ...any)
}, actual, expected string, firstLine int,
) {
	t.Helper()
	got, want := strings.Split(actual, "\n"), strings.Split(expected, "\n")
	for i := 0; i < max(len(got), len(want)); i++ {
		a, b := "<missing>", "<missing>"
		if i < len(got) {
			a = got[i]
		}
		if i < len(want) {
			b = want[i]
		}
		if a != b {
			t.Errorf("docs/go.md:%d: output got %q, want %q", firstLine+i, a, b)
		}
	}
}

type docOutputCapture struct {
	*testing.T
	messages []string
}

func (c *docOutputCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

// Given output drift, when compared, then each mismatch identifies its document line.
func TestDocsGoOutputDrift(t *testing.T) {
	for _, tc := range []struct {
		name, actual, expected, diagnostic string
	}{
		{"equal", "first\nsecond\n", "first\nsecond\n", ""},
		{"changed", "wrong\nsecond\n", "first\nsecond\n", `docs/go.md:10: output got "wrong", want "first"`},
		{"missing", "first\n", "first\nsecond\n", `docs/go.md:11: output got "", want "second"`},
		{"extra", "first\nsecond\n", "first\n", `docs/go.md:11: output got "second", want ""`},
	} {
		t.Run(tc.name, func(t *testing.T) {
			capture := &docOutputCapture{T: t}
			compareDocOutput(capture, tc.actual, tc.expected, 10)
			if tc.diagnostic == "" {
				if len(capture.messages) != 0 {
					t.Fatalf("equal output rejected: %v", capture.messages)
				}
			} else if len(capture.messages) == 0 || capture.messages[0] != tc.diagnostic {
				t.Fatalf("got diagnostics %v, want %q", capture.messages, tc.diagnostic)
			}
		})
	}
}

// Given the Rust-to-Go coverage map, when the document is checked, then every Go function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDocument(t)
	file, err := parser.ParseFile(token.NewFileSet(), "polygamma_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			value, ok := pair.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := value.X.(*ast.Ident)
			if !ok {
				return true
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md: missing function %s", name.Name)
			}
			key, ok := pair.Key.(*ast.BasicLit)
			if !ok {
				t.Fatal("function map key is not a literal")
			}
			rust, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			if !strings.Contains(doc, "| `"+rust+"` | `"+name.Name+"` |") {
				t.Errorf("docs/go.md: missing mapping %s to %s", rust, name.Name)
			}
			return true
		})
	}
	if count != 44 {
		t.Fatalf("function map has %d entries, want 44", count)
	}
}

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(name) //nolint:gosec // Names come only from fixed lists in the tests.
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// firstMarkedExample returns the unindented first docs:start part and the Output lines of example_test.go.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	src := readModuleFile(t, "example_test.go")
	_, body, ok := strings.Cut(src, "// docs:start\n")
	if !ok {
		t.Fatal("example_test.go: missing docs:start")
	}
	part, rest, ok := strings.Cut(body, "// docs:end")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	return unindentExample(part), markedExampleOutput(t, "first example", strings.SplitN(rest, "\n}", 2)[0]+"\n")
}

// Given go/README.md, when the docs test runs, then the sections of the file are in the fixed order.
func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	pos := 0
	for _, heading := range []string{
		"# special, for Go\n", "**Languages:**", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/special.svg)](https://pkg.go.dev/ricemath.com/special)",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Number types\n", "\n## Accuracy\n",
		"\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n", "<!-- user-page -->",
	} {
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md: missing or misplaced %q", strings.TrimSpace(heading))
		}
		pos += i + len(heading)
	}
}

// Given go/README.md, when compared with the first marked example, then code and output are equal.
func TestReadmeHoldsTheExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	wantCode, wantOutput := firstMarkedExample(t)
	goBlock := regexp.MustCompile("(?ms)^```go\n((?:.*?\n)?)```$").FindStringSubmatch(readme)
	if goBlock == nil {
		t.Fatal("README.md: missing go block")
	}
	_, body, ok := strings.Cut(goBlock[1], "func main() {\n")
	if !ok {
		t.Fatal("README.md: missing func main")
	}
	body = strings.TrimSuffix(strings.TrimRight(body, "\n"), "}")
	if got := unindentExample(body); got != wantCode {
		t.Errorf("README.md: go block differs from example_test.go\ngot:\n%s\nwant:\n%s", got, wantCode)
	}
	textBlock := regexp.MustCompile("(?ms)^```text\n((?:.*?\n)?)```$").FindStringSubmatch(readme)
	if textBlock == nil {
		t.Fatal("README.md: missing text block")
	}
	line := strings.Count(readme[:max(strings.Index(readme, textBlock[0]), 0)], "\n") + 2
	compareReadmeOutput(t, textBlock[1], wantOutput, line)
}

func compareReadmeOutput(t interface {
	Helper()
	Errorf(string, ...any)
}, actual, expected string, firstLine int,
) {
	t.Helper()
	got, want := strings.Split(actual, "\n"), strings.Split(expected, "\n")
	for i := 0; i < max(len(got), len(want)); i++ {
		a, b := "<missing>", "<missing>"
		if i < len(got) {
			a = got[i]
		}
		if i < len(want) {
			b = want[i]
		}
		if a != b {
			t.Errorf("README.md:%d: output got %q, want %q", firstLine+i, a, b)
		}
	}
}

// Given an output block that differs from the example, when compared, then the diagnostic names the line.
func TestReadmeOutputDriftNamesTheLine(t *testing.T) {
	capture := &docOutputCapture{T: t}
	compareReadmeOutput(capture, "erf = 2\n", "erf = 1\n", 38)
	want := `README.md:38: output got "erf = 2", want "erf = 1"`
	if len(capture.messages) != 1 || capture.messages[0] != want {
		t.Fatalf("got %v, want %q", capture.messages, want)
	}
}

// Given the package documents, when links are checked, then each is relative to an existing file or starts with https://.
func TestPackageDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	codeSpan := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`")
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(codeSpan.ReplaceAllString(readModuleFile(t, name), ""), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(path); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version is Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	log := readModuleFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %q", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md: missing the tag form go/v<version>")
	}
}

// Given the files of go/, when read, then none names a replace line for this module.
func TestNoReplaceLineInGoFiles(t *testing.T) {
	replace := regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/special\b`)
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || filepath.Base(path) == "docs_test.go" {
			return err
		}
		data, err := os.ReadFile(path) //nolint:gosec // Paths come from walking the module folder.
		if err != nil {
			return err
		}
		text := string(data)
		if strings.Contains(text, "github.com/ricemath/ricemath-special-rust/go") || replace.MatchString(text) {
			t.Errorf("%s: names a replace line or the old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
