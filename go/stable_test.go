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
	switch name {
	case "log1pexp":
		return Log1pExp(a[0]), nil
	case "log1mexp":
		return Log1mExp(a[0])
	case "logaddexp":
		return LogAddExp(a[0], a[1]), nil
	case "logsubexp":
		return LogSubExp(a[0], a[1])
	case "logsumexp":
		return LogSumExp(a), nil
	case "logit":
		return Logit(a[0])
	case "expit":
		return Expit(a[0]), nil
	case "log_expit":
		return LogExpit(a[0]), nil
	case "xlogy":
		return Xlogy(a[0], a[1]), nil
	case "xlog1py":
		return Xlog1py(a[0], a[1]), nil
	case "entr":
		return Entr(a[0]), nil
	case "rel_entr":
		return RelEntr(a[0], a[1]), nil
	case "sinc":
		return Sinc(a[0]), nil
	case "sinc_pi":
		return SincPi(a[0]), nil
	case "cosm1":
		return Cosm1(a[0]), nil
	case "exprel":
		return Exprel(a[0]), nil
	case "powm1":
		return Powm1(a[0], a[1])
	case "sqrt1pm1":
		return Sqrt1pm1(a[0])
	case "log1pmx":
		return Log1pmx(a[0])
	case "hypot3":
		return Hypot3(a[0], a[1], a[2]), nil
	}
	panic("unknown function " + name)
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
		var a []T
		var scale float64
		for _, s := range strings.Split(f[1], ",") {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatalf("line %d: %v", i+1, err)
			}
			a = append(a, T(v))
			scale = math.Max(scale, math.Abs(float64(T(v))))
		}
		got, err := stableCall(f[0], a)
		rows++
		fail := func(why string) {
			bad++
			if bad < 400 {
				t.Errorf("%s: %s: got %v, %v", line, why, got, err)
			}
		}
		if f[2] == "ERR" {
			if !errors.Is(err, ErrInvalidInput) {
				fail("want an error")
			}
			continue
		}
		if err != nil {
			fail("unexpected error")
			continue
		}
		want, perr := strconv.ParseFloat(f[2], 64)
		if perr != nil {
			t.Fatalf("line %d: %v", i+1, perr)
		}
		y := float64(got)
		switch {
		case math.IsNaN(want):
			if !math.IsNaN(y) {
				fail("want NaN")
			}
		case math.IsInf(want, 0) || math.IsInf(y, 0):
			if y != want {
				fail("want infinity")
			}
		default:
			if f[0] != "logsumexp" && f[0] != "logaddexp" && f[0] != "logsubexp" {
				scale = 0
			}
			bound := 2*e*math.Abs(want) + minPos*e + e*scale
			if math.Abs(y-want) > bound {
				fail("outside tolerance")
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
