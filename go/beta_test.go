package special

import "testing"

func gammaFamilyReplay[T Float](t *testing.T) {
	t.Helper()
	total := 0
	for name, f := range map[string]func(T) (T, error){"gamma": Gamma[T], "ln_gamma": LnGamma[T], "gamma_sign": GammaSign[T]} {
		r := replay1(t, name, f)
		total += r.rows
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
	for name, f := range map[string]func(T, T) (T, error){"beta": Beta[T], "ln_beta": LnBeta[T], "gamma_ratio": GammaRatio[T], "pochhammer": Pochhammer[T]} {
		r := replay2(t, name, f)
		total += r.rows
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
	require(t, total == choose(is32[T](), 985, 1240), total)
}
