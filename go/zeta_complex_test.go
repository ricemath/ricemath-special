package special

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type zcRow struct {
	f          string
	a, b, c, d float64
	re, im     float64
}

func zcRows(t *testing.T, name string) []zcRow {
	t.Helper()
	var out []zcRow
	for _, file := range []string{"zeta_complex.tsv", "dirichlet_characters.tsv"} {
		data, err := os.ReadFile(repoPath(t, "tests/data/zeta_complex/"+file))
		if err != nil {
			t.Fatal(err)
		}
		for _, l := range strings.Split(string(data), "\n") {
			x := strings.Split(l, "\t")
			if strings.HasPrefix(l, "#") || len(x) < 7 || x[0] != name {
				continue
			}
			n := func(i int) float64 {
				v, err := strconv.ParseFloat(x[i], 64)
				if err != nil {
					t.Fatal(err)
				}
				return v
			}
			out = append(out, zcRow{x[0], n(1), n(2), n(3), n(4), n(5), n(6)})
		}
	}
	if len(out) == 0 {
		t.Fatalf("no rows for %s", name)
	}
	return out
}

func zcRel(got Complex[float64], r zcRow) float64 {
	return math.Hypot(got.Re-r.re, got.Im-r.im) / math.Max(1, math.Hypot(r.re, r.im))
}

func TestZetaComplexGrid(t *testing.T) {
	for _, r := range zcRows(t, "zeta_complex") {
		got, err := ZetaComplex(r.a, r.b)
		if err != nil {
			t.Fatal(err)
		}
		if e := zcRel(got, r); e > 1e-9 {
			t.Fatalf("zeta(%v+%vi): error %e", r.a, r.b, e)
		}
	}
}

func TestHurwitzComplexGrid(t *testing.T) {
	for _, r := range zcRows(t, "hurwitz_zeta_complex") {
		got, err := HurwitzZetaComplex(r.a, r.b, r.c)
		if err != nil {
			t.Fatal(err)
		}
		if e := zcRel(got, r); e > 1e-10 {
			t.Fatalf("hurwitz(%v+%vi, %v): error %e", r.a, r.b, r.c, e)
		}
	}
}

func TestThetaHardyGramValues(t *testing.T) {
	for _, r := range zcRows(t, "riemann_siegel_theta") {
		v, err := RiemannSiegelTheta(r.a)
		if err != nil || math.Abs(v-r.re)/math.Max(1, math.Abs(r.re)) > 1e-10 {
			t.Fatalf("theta(%v) = %v, %v; want %v", r.a, v, err, r.re)
		}
	}
	for _, r := range zcRows(t, "hardy_z") {
		lim := 1e-9
		if r.a >= 1e4 {
			lim = 5e-8
		}
		v, err := HardyZ(r.a)
		if err != nil || math.Abs(v-r.re) > lim {
			t.Fatalf("Z(%v) = %v, %v; want %v", r.a, v, err, r.re)
		}
	}
	for _, r := range zcRows(t, "gram_point") {
		g, err := GramPoint[float64](int(r.a))
		if err != nil || math.Abs(g-r.re) > 1e-8 {
			t.Fatalf("gram(%v) = %v, %v; want %v", r.a, g, err, r.re)
		}
	}
}

func TestZetaZeros(t *testing.T) {
	rows := zcRows(t, "zeta_zero")
	if len(rows) != 200 {
		t.Fatalf("rows %d", len(rows))
	}
	for _, r := range rows {
		z, err := ZetaZero[float64](int(r.a))
		if err != nil || math.Abs(z-r.re) > 1e-7 {
			t.Fatalf("zero %v = %v, %v; want %v", r.a, z, err, r.re)
		}
	}
}

func TestStieltjes(t *testing.T) {
	for _, r := range zcRows(t, "stieltjes_gamma") {
		v, err := StieltjesGamma[float64](int(r.a))
		if err != nil || math.Abs(v-r.re) > 1e-15*math.Max(1, math.Abs(r.re)) {
			t.Fatalf("gamma_%v = %v, %v; want %v", r.a, v, err, r.re)
		}
	}
}

func TestDirichletCharacters(t *testing.T) {
	for _, r := range zcRows(t, "dirichlet_value") {
		chi, err := NewDirichletCharacter(uint32(r.a), uint32(r.b))
		if err != nil {
			t.Fatal(err)
		}
		v := DirichletValue[float64](chi, uint32(r.c))
		if math.Hypot(v.Re-r.re, v.Im-r.im) > 1e-14 {
			t.Fatalf("chi_%v(%v, %v) = %v; want %v+%vi", r.a, r.b, r.c, v, r.re, r.im)
		}
	}
	for _, r := range zcRows(t, "dirichlet_props") {
		chi, err := NewDirichletCharacter(uint32(r.a), uint32(r.b))
		if err != nil {
			t.Fatal(err)
		}
		if chi.Order() != uint32(r.c) || chi.Conductor() != uint32(r.d) ||
			chi.IsEven() != (r.re > 0.5) || chi.IsPrincipal() != (r.im > 0.5) {
			t.Fatalf("props of q=%v n=%v differ", r.a, r.b)
		}
	}
}

func TestDirichletLGrid(t *testing.T) {
	for _, r := range zcRows(t, "dirichlet_l") {
		chi, err := NewDirichletCharacter(uint32(r.a), uint32(r.b))
		if err != nil {
			t.Fatal(err)
		}
		got, err := DirichletL(r.c, r.d, chi)
		if err != nil {
			t.Fatal(err)
		}
		if e := zcRel(got, r); e > 1e-9 {
			t.Fatalf("L q=%v n=%v s=%v+%vi: error %e", r.a, r.b, r.c, r.d, e)
		}
	}
	chi4 := must1(NewDirichletCharacter(4, 3))
	l1, err := DirichletL(1.0, 0.0, chi4)
	if err != nil || math.Abs(l1.Re-math.Pi/4) > 1e-14 {
		t.Fatalf("L(1, chi_4) = %v, %v", l1, err)
	}
}

func TestZetaComplexIdentitiesAndUncertainty(t *testing.T) {
	if z := must1(ZetaComplex(-2.0, 0.0)); z != (Complex[float64]{}) {
		t.Fatalf("trivial zero %v", z)
	}
	m1 := must1(ZetaComplex(-1.0, 0.0))
	if math.Abs(m1.Re+1.0/12) > 1e-14 {
		t.Fatalf("zeta(-1) = %v", m1)
	}
	f32, err := ZetaComplex(float32(2), 0)
	if err != nil || math.Abs(float64(f32.Re)-1.644934) > 1e-5 {
		t.Fatalf("float32 zeta(2) = %v, %v", f32, err)
	}
	m := Measured{Value: 100, StdDev: 0.01}
	u := HardyZU(m)
	z := must1(HardyZ(100.0))
	if u.Value != z || !(u.StdDev > 0) {
		t.Fatalf("HardyZU = %+v", u)
	}
	th := RiemannSiegelThetaU(m)
	want := 0.01 * 0.5 * math.Log(100/(2*math.Pi))
	if math.Abs(th.StdDev-want) > 1e-4 {
		t.Fatalf("theta std dev %v, want %v", th.StdDev, want)
	}
}

func TestZetaComplexInvalidInputs(t *testing.T) {
	_, err := ZetaComplex(1.0, 0.0)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("pole: %v", err)
	}
	checks := map[string]error{}
	_, checks["nan"] = ZetaComplex(math.NaN(), 0)
	_, checks["im"] = ZetaComplex(0.5, 1e4+1)
	_, checks["re"] = ZetaComplex(300.0, 0)
	_, checks["a0"] = HurwitzZetaComplex(2.0, 0, 0)
	_, checks["reneg"] = HurwitzZetaComplex(-1.0, 0, 1)
	_, checks["theta"] = RiemannSiegelTheta(1e6 + 1)
	_, checks["hardy"] = HardyZ(math.Inf(1))
	_, checks["gram"] = GramPoint[float64](-2)
	_, checks["zero0"] = ZetaZero[float64](0)
	_, checks["zero big"] = ZetaZero[float64](10001)
	_, checks["gamma"] = StieltjesGamma[float64](21)
	_, checks["q"] = NewDirichletCharacter(0, 1)
	_, checks["n"] = NewDirichletCharacter(8, 2)
	chi := must1(NewDirichletCharacter(5, 2))
	_, checks["lre"] = DirichletL(-1.0, 0, chi)
	_, checks["lim"] = DirichletL(0.5, 2000, chi)
	for k, e := range checks {
		if !errors.Is(e, ErrInvalidInput) {
			t.Errorf("%s: %v is not InvalidInput", k, e)
		}
	}
	p := must1(NewDirichletCharacter(5, 1))
	if _, err := DirichletL(1.0, 0, p); !errors.Is(err, ErrNoValue) {
		t.Errorf("principal pole: %v", err)
	}
}

func TestZetaComplexConstantsMatchRust(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "src/zeta_complex/consts.rs"))
	if err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{"EM_C": len(zcEmC), "STIELTJES": len(zcStieltjes), "STIRLING": len(zcStirling), "PSI": len(zcPsi)} {
		if !strings.Contains(string(data), "const "+name+": [f64; "+strconv.Itoa(n)+"]") {
			t.Errorf("%s: length %d differs from the Rust table", name, n)
		}
	}
}
