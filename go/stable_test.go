package special

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// stableCall evaluates one function by its name in the reference file.
func stableCall[T Float](name string, a []T) (T, error) {
	if r, ok := stableCallPlain(name, a); ok {
		return r, nil
	}
	switch name {
	case "log1mexp":
		return Log1mExp(a[0])
	case "logsubexp":
		return LogSubExp(a[0], a[1])
	case "logit":
		return Logit(a[0])
	case "powm1":
		return Powm1(a[0], a[1])
	case "sqrt1pm1":
		return Sqrt1pm1(a[0])
	case "log1pmx":
		return Log1pmx(a[0])
	}
	panic("unknown function " + name)
}

// stableCallPlain handles the functions that never return an error.
func stableCallPlain[T Float](name string, a []T) (T, bool) {
	var r T
	switch name {
	case "log1pexp":
		r = Log1pExp(a[0])
	case "logaddexp":
		r = LogAddExp(a[0], a[1])
	case "logsumexp":
		r = LogSumExp(a)
	case "expit":
		r = Expit(a[0])
	case "log_expit":
		r = LogExpit(a[0])
	case "xlogy":
		r = Xlogy(a[0], a[1])
	case "xlog1py":
		r = Xlog1py(a[0], a[1])
	case "entr":
		r = Entr(a[0])
	case "rel_entr":
		r = RelEntr(a[0], a[1])
	case "sinc":
		r = Sinc(a[0])
	case "sinc_pi":
		r = SincPi(a[0])
	case "cosm1":
		r = Cosm1(a[0])
	case "exprel":
		r = Exprel(a[0])
	case "hypot3":
		r = Hypot3(a[0], a[1], a[2])
	default:
		return r, false
	}
	return r, true
}

// parseStableArgs reads the comma list of inputs and the largest magnitude.
func parseStableArgs[T Float](t *testing.T, i int, list string) (args []T, tail float64) {
	t.Helper()
	parts := strings.Split(list, ",")
	a := make([]T, 0, len(parts))
	var scale float64
	for _, s := range strings.Split(list, ",") {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatalf("line %d: %v", i+1, err)
		}
		a = append(a, T(v))
		scale = math.Max(scale, math.Abs(float64(T(v))))
	}
	return a, scale
}

// stableWhy returns the failure of one result, or "" when it passes.
func stableWhy(name string, want, y, scale, e, minPos float64) string {
	switch {
	case math.IsNaN(want):
		if !math.IsNaN(y) {
			return "want NaN"
		}
	case math.IsInf(want, 0) || math.IsInf(y, 0):
		if y != want {
			return "want infinity"
		}
	default:
		if name != "logsumexp" && name != "logaddexp" && name != "logsubexp" {
			scale = 0
		}
		if math.Abs(y-want) > 2*e*math.Abs(want)+minPos*e+e*scale {
			return "outside tolerance"
		}
	}
	return ""
}

// replayStable reads a reference file of tests/data in place with the tolerance of tests/stable.rs.
func replayStable[T Float](t *testing.T, file string) int {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, "tests/data/"+file))
	if err != nil {
		t.Fatal(err)
	}
	e := float64(epsilon[T]())
	minPos := float64(minPositive[T]())
	rows, bad := 0, 0
	for i, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		a, scale := parseStableArgs[T](t, i, f[1])
		got, err := stableCall(f[0], a)
		rows++
		why := ""
		switch {
		case f[2] == "ERR":
			if !errors.Is(err, ErrInvalidInput) {
				why = "want an error"
			}
		case err != nil:
			why = "unexpected error"
		default:
			want, perr := strconv.ParseFloat(f[2], 64)
			if perr != nil {
				t.Fatalf("line %d: %v", i+1, perr)
			}
			why = stableWhy(f[0], want, float64(got), scale, e, minPos)
		}
		if why != "" {
			bad++
			if bad < 400 {
				t.Errorf("%s: %s: got %v, %v", line, why, got, err)
			}
		}
	}
	return rows
}

func TestStableReplayFloat64(t *testing.T) {
	if n := replayStable[float64](t, "stable.dat"); n < 3000 {
		t.Fatalf("only %d rows", n)
	}
}

func TestStableReplayFloat32(t *testing.T) {
	if n := replayStable[float32](t, "stable_f32.dat"); n < 2000 {
		t.Fatalf("only %d rows", n)
	}
}

func TestStableInvalidInput(t *testing.T) {
	_, err := Logit(2.0)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "p" {
		t.Fatalf("Logit(2): %v", err)
	}
	if _, err := LogSumExpWeighted([]float64{1}, []float64{1, 2}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("length mismatch: %v", err)
	}
}

func TestStableWeightedSumGivesLogAndSign(t *testing.T) {
	r, err := LogSumExpWeighted([]float64{0, 0}, []float64{1, -3})
	if err != nil || math.Abs(r.Log-math.Ln2) > 1e-15 || r.Sign != -1 {
		t.Fatalf("got %+v, %v", r, err)
	}
	if v := LogSumExp[float64](nil); !math.IsInf(v, -1) {
		t.Fatalf("empty: %v", v)
	}
}
