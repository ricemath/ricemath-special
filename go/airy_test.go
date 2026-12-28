package special

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func airyCall[T Float](t *testing.T, name string, x T) (T, error) {
	t.Helper()
	switch name {
	case "airy_ai":
		return AiryAi(x)
	case "airy_aip":
		return AiryAip(x)
	case "airy_bi":
		return AiryBi(x)
	case "airy_bip":
		return AiryBip(x)
	case "airy_aie":
		return AiryAie(x)
	case "airy_aipe":
		return AiryAipe(x)
	case "airy_bie":
		return AiryBie(x)
	case "airy_bipe":
		return AiryBipe(x)
	case "airy":
		v, err := Airy(x)
		return v.Ai, err
	case "airy_scaled":
		v, err := AiryScaled(x)
		return v.Ai, err
	}
	if strings.HasSuffix(name, "_zeros") {
		out := make([]T, int(math.Round(float64(x))))
		fn := map[string]func([]T) error{
			"airy_ai_zeros": AiryAiZeros[T], "airy_aip_zeros": AiryAipZeros[T],
			"airy_bi_zeros": AiryBiZeros[T], "airy_bip_zeros": AiryBipZeros[T],
		}[name]
		if err := fn(out); err != nil {
			return 0, err
		}
		return out[len(out)-1], nil
	}
	panic("unknown function " + name)
}

func TestAiryReplay(t *testing.T) { testAiryReplay[float64](t); testAiryReplay[float32](t) }

func testAiryReplay[T Float](t *testing.T) {
	t.Helper()
	file := "tests/data/airy/airy" + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := repoTable(t, file)
	require(t, err == nil, err)
	require(t, len(table.Rows) > 150, "row count", len(table.Rows))
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		got, ferr := airyCall(t, col("function"), T(num(col("x"))))
		if want := col("error"); want != "-" {
			require(t, expectedError(want, ferr), row, ferr)
			continue
		}
		require(t, ferr == nil, row, ferr)
		scale := num(col("scale"))
		bound := num(col("k")) * eps[T]() * scale
		okO := math.Abs(float64(got)-num(col("o"))) <= bound
		peer := num(col("peer"))
		okX := math.IsNaN(peer) || math.Abs(float64(got)-peer) <= math.Max(bound, 1e-8*scale)
		require(t, okO && okX, row, got, bound)
	}
}

func TestAiryZerosMatchReference(t *testing.T) {
	table, err := repoTable(t, "tests/data/airy/zeros.tsv")
	require(t, err == nil, err)
	fns := map[string]func([]float64) error{
		"ai": AiryAiZeros[float64], "aip": AiryAipZeros[float64],
		"bi": AiryBiZeros[float64], "bip": AiryBipZeros[float64],
	}
	for kind, fn := range fns {
		out := make([]float64, 60)
		require(t, fn(out) == nil, kind)
		n := 0
		for _, row := range table.Rows {
			if row[table.Col("kind")] != kind {
				continue
			}
			want := num(row[table.Col("zero")])
			require(t, math.Abs(out[n]-want) <= 8*eps[float64]()*math.Abs(want), kind, n, out[n], want)
			n++
		}
		require(t, n == 60, kind, n)
	}
}

func TestAiryAllFourMatchesSingleCalls(t *testing.T) {
	for _, x := range []float64{-30, -2.5, 0, 0.7, 12} {
		all, err := Airy(x)
		require(t, err == nil, err)
		ai := must1(AiryAi(x))
		bip := must1(AiryBip(x))
		require(t, all.Ai == ai && all.Bip == bip, x)
	}
}

func TestAiryInvalidInputs(t *testing.T) {
	var input *InvalidInputError
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := AiryAi(x)
		require(t, errors.As(err, &input) && input.Name == "x", err)
	}
	_, err := AiryBie(-0.5)
	require(t, errors.Is(err, ErrInvalidInput), err)
	_, err = AiryBi(200.0)
	require(t, errors.Is(err, ErrNoValue), err)
	err = AiryAiZeros(make([]float64, MaxAiryZeros+1))
	require(t, errors.As(err, &input) && input.Name == "out", err)
	require(t, AiryBiZeros([]float64{}) == nil, "empty slice")
}

func TestAiryConstantsMatchRust(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "src/airy_consts.rs"))
	require(t, err == nil, err)
	text := strings.ReplaceAll(string(data), "_", "")
	for _, lit := range []string{
		"0.3550280538878172", "2.05233632436212e-17", "0.2588194037928068",
		"-2.522243111610832e-17", "1.2246467991473532e-16",
	} {
		require(t, strings.Contains(text, lit), lit)
	}
}
