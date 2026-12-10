package special

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	data, err := repoFile(t, "docs/go.md"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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
