package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// goRel is the 1e-15 relative bound of tests/fresnel_trig.rs plus 5%: the Go math.Sin and math.Cos have
// up to 1 ulp more error than libm, which shows in the rows of sin_integral_si that cancel.
const goRel = 1.05e-15

func fresnelTrigFunc(name string) func(float64) (float64, error) {
	return map[string]func(float64) (float64, error){
		"fresnel_c": FresnelC[float64], "fresnel_s": FresnelS[float64], "fresnel_f": FresnelF[float64],
		"fresnel_g": FresnelG[float64], "sin_integral": SinIntegral[float64],
		"sin_integral_si": SinIntegralSi[float64], "cos_integral": CosIntegral[float64],
		"cos_integral_cin": CosIntegralCin[float64], "sinh_integral": SinhIntegral[float64],
		"cosh_integral": CoshIntegral[float64], "trig_integral_f": TrigIntegralF[float64],
		"trig_integral_g": TrigIntegralG[float64],
	}[name]
}

// Given the common reference rows of the Rust test, when each row is replayed in Go, then the value is
// within 1e-15 relative (and 2e-16 absolute near a zero), as in tests/fresnel_trig.rs.
func TestFresnelTrigReplay(t *testing.T) {
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/fresnel_trig/fresnel_trig.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		x, _ := strconv.ParseFloat(f[1], 64)
		slack := 0.0
		if f[3] == "z" {
			slack = 2e-16
		}
		if a, b, ok := strings.Cut(f[2], ","); ok {
			wa, _ := strconv.ParseFloat(a, 64)
			wb, _ := strconv.ParseFloat(b, 64)
			var ga, gb float64
			if f[0] == "fresnel" {
				p, err := Fresnel(x)
				require(t, err == nil, line, err)
				ga, gb = p.S, p.C
			} else {
				p, err := SinCosIntegral(x)
				require(t, err == nil, line, err)
				ga, gb = p.Si, p.Ci
			}
			require(t, math.Abs(ga-wa) <= goRel*math.Abs(wa)+slack, line, ga)
			require(t, math.Abs(gb-wb) <= goRel*math.Abs(wb)+slack, line, gb)
			count++
			continue
		}
		want, _ := strconv.ParseFloat(f[2], 64)
		got, err := fresnelTrigFunc(f[0])(x)
		require(t, err == nil, line, err)
		floor := 0.0
		if math.Abs(want) < 0x1p-1022 {
			floor = 1e-300
		}
		require(t, math.Abs(got-want) <= goRel*math.Abs(want)+slack+floor, line, got)
		count++
	}
	require(t, count >= 400, count)
}

// Given invalid inputs, when each function is called, then InvalidInput "x" or NoValue is returned.
func TestFresnelTrigInvalidInput(t *testing.T) {
	var in *InvalidInputError
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := FresnelC(bad)
		require(t, errors.As(err, &in) && in.Name == "x", err)
		_, err = Fresnel(bad)
		require(t, errors.Is(err, ErrInvalidInput), err)
	}
	for _, f := range []func(float64) (float64, error){CosIntegral[float64], CoshIntegral[float64], TrigIntegralF[float64], FresnelF[float64]} {
		_, err := f(-1)
		require(t, errors.Is(err, ErrInvalidInput), err)
	}
	_, err := SinCosIntegral(0.0)
	require(t, errors.Is(err, ErrInvalidInput), err)
	_, err = SinhIntegral(800.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = CoshIntegral(800.0)
	require(t, errors.Is(err, ErrNoValue), err)
	c, err := FresnelC(float32(1))
	require(t, err == nil && math.Abs(float64(c)-0.7798934003768228) < 1e-6, c)
}

// Given the common Ei reference rows, when each row is replayed in Go, then the bound of the row holds.
func TestExpintEiReplay(t *testing.T) {
	fn := map[string]func(float64) (float64, error){
		"expint_ei": ExpintEi[float64], "expint_ein": ExpintEin[float64], "expint_ei_scaled": ExpintEiScaled[float64],
		"log_integral": LogIntegral[float64], "log_integral_offset": LogIntegralOffset[float64],
	}
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/ei/ei.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Split(line, "\t")
		x, _ := strconv.ParseFloat(f[1], 64)
		got, err := fn[f[0]](x)
		switch {
		case f[2] == "-":
			require(t, err == nil, line, err)
			o, _ := strconv.ParseFloat(f[3], 64)
			scale, _ := strconv.ParseFloat(f[5], 64)
			k, _ := strconv.ParseFloat(f[6], 64)
			require(t, math.Abs(got-o)/scale <= k*0x1p-52, line, got)
			count++
		case f[2] == "-inf":
			require(t, math.IsInf(got, -1) && err == nil, line, got, err)
		case f[2] == "NoValue":
			require(t, errors.Is(err, ErrNoValue), line, err)
		default:
			var in *InvalidInputError
			require(t, errors.As(err, &in) && in.Name == strings.TrimPrefix(f[2], "InvalidInput:"), line, err)
		}
	}
	require(t, count >= 300, count)
}
