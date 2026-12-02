//nolint:unused // Argument-shape adapters are shared with later function rows.
package special

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

type (
	reporter interface {
		Helper()
		Errorf(string, ...any)
	}
	report struct {
		rows, errorRows, xRows, monoSteps int
		worst                             float64
	}
)

func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic("bad number: " + field)
	}
	return v
}

func opt(field string) (float64, bool) {
	if field == "-" {
		return 0, false
	}
	return num(field), true
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

//nolint:revive // Match the Rust replay helper name; this helper does not use channels.
func close[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func finish(t reporter, file string, failures failures) {
	t.Helper()
	if len(failures) != 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 3)
	for _, col := range []string{"a1", "a2", "a3"} {
		if v, ok := opt(row[table.Col(col)]); ok {
			a = append(a, T(v))
		}
	}
	return a
}

func replay1[T Float](t reporter, name string, f func(T) (T, error)) report {
	return replay(t, name, func(a []T) (T, error) { return f(a[0]) })
}

func replay2[T Float](t reporter, name string, f func(T, T) (T, error)) report {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1]) })
}

func replay3[T Float](t reporter, name string, f func(T, T, T) (T, error)) report {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

func expectedError(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var input *InvalidInputError
		return errors.As(err, &input) && input.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

// replay preserves all route O, X and P bounds from tests/common/mod.rs.
func replay[T Float](t reporter, name string, f func([]T) (T, error)) report {
	t.Helper()
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		panic(err)
	}
	r := report{}
	failures := failures{}
	last := make(map[string][2]float64)
	for _, row := range table.Rows {
		if row[table.Col("function")] != name {
			continue
		}
		r.rows++
		col := func(key string) string { return row[table.Col(key)] }
		at := fmt.Sprintf("%s %s(%s, %s, %s)", file, name, col("a1"), col("a2"), col("a3"))
		got, err := f(args[T](table, row))
		if want := col("error"); want != "-" {
			r.errorRows++
			failures.check(expectedError(want, err), "%s: expected %s, got %g, %v", at, want, got, err)
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected error %v", at, err))
			continue
		}
		failures = append(failures, checkRoutes[T](&r, col, float64(got), at, last)...)
	}
	failures.check(r.rows > 0, "no rows of %s", name)
	finish(t, file, failures)
	return r
}

func checkRoutes[T Float](r *report, col func(string) string, y float64, at string, last map[string][2]float64) failures {
	failures := failures{}
	o := num(col("o"))
	unit := eps[T]() * num(col("scale"))
	bound := num(col("k")) * unit
	if unit > 0 {
		r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
	}
	failures.check(within(math.Abs(y-o), bound), "%s: route O: got %g, oracle %g, bound %g", at, y, o, bound)
	if x, ok := opt(col("x")); ok {
		r.xRows++
		failures.check(within(math.Abs(y-x), bound+math.Abs(x-o)), "%s: route X", at)
	}
	if direction := col("mono"); direction != "-" {
		if previous, ok := last[col("group")]; ok {
			r.monoSteps++
			step := y - previous[0]
			if direction != "up" {
				step = previous[0] - y
			}
			failures.check(within(-step, 2*math.Max(bound, previous[1])), "%s: route P: not %s", at, direction)
		}
		last[col("group")] = [2]float64{y, bound}
	}
	return failures
}

type failures []string

func (f *failures) check(ok bool, format string, a ...any) {
	if !ok {
		*f = append(*f, fmt.Sprintf(format, a...))
	}
}
