package special

import (
	"errors"
	"math"
)

// Row status codes of CallArray. They have the values and meanings of the bulk table of the
// Rust, C and Python calls.
const (
	// StatusOK means the row has a value.
	StatusOK int32 = 0
	// StatusInvalidInput means the row has an invalid input.
	StatusInvalidInput int32 = 1
	// StatusNoValue means the row has no value (a pole, an end point or an overflow).
	StatusNoValue int32 = 2
	// StatusNoConvergence means the iteration of the row did not converge.
	StatusNoConvergence int32 = 3
)

// ErrBulkCall marks a mistake in the call of CallArray itself: an unknown function name, a wrong
// number of columns, or columns of other lengths. It is found before any value is written.
var ErrBulkCall = errors.New("bulk call")

type bulkEntry struct {
	name string
	one  func(float64) (float64, error)
	two  func(float64, float64) (float64, error)
}

// bulkTable has the functions of the bulk table of the Rust crate that this module ports. The
// real-order Bessel functions (bessel_i_nu and the other five) are not in this module.
var bulkTable = [...]bulkEntry{
	{"gamma", Gamma[float64], nil},
	{"ln_gamma", LnGamma[float64], nil},
	{"gamma_sign", GammaSign[float64], nil},
	{"gamma_ratio", nil, GammaRatio[float64]},
	{"pochhammer", nil, Pochhammer[float64]},
	{"binomial", nil, Binomial[float64]},
	{"ln_binomial", nil, LnBinomial[float64]},
	{"ln_pochhammer", nil, LnPochhammer[float64]},
	{"gamma_p_inv", nil, GammaPInv[float64]},
	{"gamma_q_inv", nil, GammaQInv[float64]},
	{"expint_e1", ExpintE1[float64], nil},
	{"gamma_p", nil, GammaP[float64]},
	{"gamma_q", nil, GammaQ[float64]},
	{"student_t_cdf", nil, StudentTCdf[float64]},
	{"beta", nil, Beta[float64]},
	{"ln_beta", nil, LnBeta[float64]},
	{"erf", Erf[float64], nil},
	{"erfc", Erfc[float64], nil},
	{"erf_inv", ErfInv[float64], nil},
	{"erfc_inv", ErfcInv[float64], nil},
	{"normal_quantile", NormalQuantile[float64], nil},
	{"normal_quantile_upper", NormalQuantileUpper[float64], nil},
	{"ln_normal_quantile", LnNormalQuantile[float64], nil},
	{"erfcx", Erfcx[float64], nil},
	{"dawson", Dawson[float64], nil},
	{"erfi", Erfi[float64], nil},
	{"ln_erfc", LnErfc[float64], nil},
	{"normal_cdf", NormalCdf[float64], nil},
	{"ln_normal_cdf", LnNormalCdf[float64], nil},
	{"bessel_j0", BesselJ0[float64], nil},
	{"bessel_j1", BesselJ1[float64], nil},
	{"bessel_y0", BesselY0[float64], nil},
	{"bessel_y1", BesselY1[float64], nil},
	{"bessel_i0", BesselI0[float64], nil},
	{"bessel_i1", BesselI1[float64], nil},
	{"bessel_i0e", BesselI0e[float64], nil},
	{"bessel_i1e", BesselI1e[float64], nil},
	{"bessel_k0", BesselK0[float64], nil},
	{"bessel_k1", BesselK1[float64], nil},
	{"bessel_k0e", BesselK0e[float64], nil},
	{"bessel_k1e", BesselK1e[float64], nil},
}

func bulkStatus(err error) int32 {
	switch {
	case errors.Is(err, ErrNoValue):
		return StatusNoValue
	case errors.Is(err, ErrNoConvergence):
		return StatusNoConvergence
	default:
		return StatusInvalidInput
	}
}

// CallArray calls the plain function name for every row of the input columns, in float64.
//
// Give one column for each input of the function, in the order of the plain signature. A column of
// length 1 is used for every row. The result slice has one value for each row, and the status
// slice has one code for each row (StatusOK, StatusInvalidInput, StatusNoValue or
// StatusNoConvergence). A bad row has NaN and a status that is not 0; the other rows keep the bits
// of the plain call, and the call goes on. The loop is inside the library: this is one call for the
// whole column. A mistake in the call itself returns an error that wraps ErrBulkCall, and no value is written.
//
//	value, status, err := special.CallArray("erf", []float64{0, 0.5, 1})
func CallArray(name string, columns ...[]float64) (value []float64, status []int32, err error) {
	var e *bulkEntry
	for i := range bulkTable {
		if bulkTable[i].name == name {
			e = &bulkTable[i]
			break
		}
	}
	if e == nil {
		return nil, nil, errors.Join(ErrBulkCall, errors.New("unknown function "+name))
	}
	arity := 1
	if e.two != nil {
		arity = 2
	}
	if len(columns) != arity {
		return nil, nil, errors.Join(ErrBulkCall, errors.New("wrong number of columns"))
	}
	rows := 1
	for _, c := range columns {
		if len(c) != 1 {
			rows = len(c)
		}
	}
	for _, c := range columns {
		if len(c) != 1 && len(c) != rows {
			return nil, nil, errors.Join(ErrBulkCall, errors.New("columns of other lengths"))
		}
	}
	value = make([]float64, rows)
	status = make([]int32, rows)
	pick := func(c []float64, i int) float64 { return c[min(i, len(c)-1)] }
	first := columns[0]
	var second []float64
	if arity == 2 {
		second = columns[1]
	}
	for i := range value {
		var v float64
		var err error
		if arity == 1 {
			v, err = e.one(pick(first, i))
		} else {
			v, err = e.two(pick(first, i), pick(second, i))
		}
		if err != nil {
			value[i], status[i] = math.NaN(), bulkStatus(err)
		} else {
			value[i] = v
		}
	}
	return value, status, nil
}
