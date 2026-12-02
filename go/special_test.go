package special

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-special-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestErrors(t *testing.T) {
	var invalid *InvalidInputError
	var noValue *NoValueError
	var noConvergence *NoConvergenceError
	cases := []struct {
		err      error
		sentinel error
		text     string
		target   any
	}{
		{&InvalidInputError{Name: "x", Reason: "must be finite"}, ErrInvalidInput, "invalid input x: must be finite", &invalid},
		{&NoValueError{Reason: "pole"}, ErrNoValue, "no value: pole", &noValue},
		{&NoConvergenceError{Reason: "series"}, ErrNoConvergence, "no convergence: series", &noConvergence},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("context: %w", tc.err)
		for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence, errors.New("other"), nil} {
			if errors.Is(wrapped, sentinel) != errors.Is(sentinel, tc.sentinel) {
				t.Errorf("errors.Is(%v, %v)", wrapped, sentinel)
			}
		}
		if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
			t.Errorf("errors.As lost type or fields: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Errorf("got %q, want %q", tc.err.Error(), tc.text)
		}
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"values.tsv": 4057, "values_f32.tsv": 3139} {
		path := "../tests/fixtures/" + name
		table, err := fixture.Read(path)
		if err != nil {
			t.Fatal(err)
		}
		data, err := os.ReadFile(path) //nolint:gosec // Paths come only from the fixed fixture names above.
		if err != nil {
			t.Fatal(err)
		}
		for _, line := range strings.Split(string(data), "\n") {
			if !strings.HasPrefix(line, "#") {
				if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
					t.Fatalf("%s: columns differ from header", name)
				}
				break
			}
		}
		if len(table.Rows) != count || table.Col("absent") != -1 {
			t.Fatalf("%s: rows=%d, want %d; absent column=%d", name, len(table.Rows), count, table.Col("absent"))
		}
		for i, column := range table.Columns {
			if table.Col(column) != i {
				t.Fatalf("%s: column %q", name, column)
			}
		}
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("missing file: %v", err)
	}
	for _, content := range []string{"a\tb\nonly-one\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", content)
		}
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatalf("missing: %v %v", ok, err)
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted invalid number")
			}
		default:
			if err != nil || !ok || (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
				t.Fatalf("%s: %v %v %v", field, v, ok, err)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list: %v %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatalf("missing list: %v %v", values, err)
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted invalid list %q", field)
		}
	}
}
