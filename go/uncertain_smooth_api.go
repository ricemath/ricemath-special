package special

// U and Propagate forms of the smooth one-input functions. U takes one Measured; Propagate takes
// one-element slices and an optional 1x1 correlation matrix, and returns the gradient.

// ErfU is Erf for a measured input: the plain value and its standard deviation.
func ErfU(x Measured) Result { return erfRule.u(x) }

// ErfPropagate is Erf for slices of values and standard deviations.
func ErfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfRule.propagate(value, stdDev, corr)
}

// ErfcU is Erfc for a measured input: the plain value and its standard deviation.
func ErfcU(x Measured) Result { return erfcRule.u(x) }

// ErfcPropagate is Erfc for slices of values and standard deviations.
func ErfcPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfcRule.propagate(value, stdDev, corr)
}

// ErfInvU is ErfInv for a measured input: the plain value and its standard deviation.
func ErfInvU(x Measured) Result { return erfInvRule.u(x) }

// ErfInvPropagate is ErfInv for slices of values and standard deviations.
func ErfInvPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfInvRule.propagate(value, stdDev, corr)
}

// ErfcInvU is ErfcInv for a measured input: the plain value and its standard deviation.
func ErfcInvU(x Measured) Result { return erfcInvRule.u(x) }

// ErfcInvPropagate is ErfcInv for slices of values and standard deviations.
func ErfcInvPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfcInvRule.propagate(value, stdDev, corr)
}

// NormalQuantileU is NormalQuantile for a measured input: the plain value and its standard deviation.
func NormalQuantileU(x Measured) Result { return normalQuantileRule.u(x) }

// NormalQuantilePropagate is NormalQuantile for slices of values and standard deviations.
func NormalQuantilePropagate(value, stdDev []float64, corr [][]float64) Result {
	return normalQuantileRule.propagate(value, stdDev, corr)
}

// NormalQuantileUpperU is NormalQuantileUpper for a measured input: the plain value and its standard deviation.
func NormalQuantileUpperU(x Measured) Result { return normalQuantileUpperRule.u(x) }

// NormalQuantileUpperPropagate is NormalQuantileUpper for slices of values and standard deviations.
func NormalQuantileUpperPropagate(value, stdDev []float64, corr [][]float64) Result {
	return normalQuantileUpperRule.propagate(value, stdDev, corr)
}

// LnNormalQuantileU is LnNormalQuantile for a measured input: the plain value and its standard deviation.
func LnNormalQuantileU(x Measured) Result { return lnNormalQuantileRule.u(x) }

// LnNormalQuantilePropagate is LnNormalQuantile for slices of values and standard deviations.
func LnNormalQuantilePropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnNormalQuantileRule.propagate(value, stdDev, corr)
}

// ErfcxU is Erfcx for a measured input: the plain value and its standard deviation.
func ErfcxU(x Measured) Result { return erfcxRule.u(x) }

// ErfcxPropagate is Erfcx for slices of values and standard deviations.
func ErfcxPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfcxRule.propagate(value, stdDev, corr)
}

// DawsonU is Dawson for a measured input: the plain value and its standard deviation.
func DawsonU(x Measured) Result { return dawsonRule.u(x) }

// DawsonPropagate is Dawson for slices of values and standard deviations.
func DawsonPropagate(value, stdDev []float64, corr [][]float64) Result {
	return dawsonRule.propagate(value, stdDev, corr)
}

// ErfiU is Erfi for a measured input: the plain value and its standard deviation.
func ErfiU(x Measured) Result { return erfiRule.u(x) }

// ErfiPropagate is Erfi for slices of values and standard deviations.
func ErfiPropagate(value, stdDev []float64, corr [][]float64) Result {
	return erfiRule.propagate(value, stdDev, corr)
}

// LnErfcU is LnErfc for a measured input: the plain value and its standard deviation.
func LnErfcU(x Measured) Result { return lnErfcRule.u(x) }

// LnErfcPropagate is LnErfc for slices of values and standard deviations.
func LnErfcPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnErfcRule.propagate(value, stdDev, corr)
}

// NormalCdfU is NormalCdf for a measured input: the plain value and its standard deviation.
func NormalCdfU(x Measured) Result { return normalCdfRule.u(x) }

// NormalCdfPropagate is NormalCdf for slices of values and standard deviations.
func NormalCdfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return normalCdfRule.propagate(value, stdDev, corr)
}

// LnNormalCdfU is LnNormalCdf for a measured input: the plain value and its standard deviation.
func LnNormalCdfU(x Measured) Result { return lnNormalCdfRule.u(x) }

// LnNormalCdfPropagate is LnNormalCdf for slices of values and standard deviations.
func LnNormalCdfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnNormalCdfRule.propagate(value, stdDev, corr)
}

// GammaU is Gamma for a measured input: the plain value and its standard deviation.
func GammaU(x Measured) Result { return gammaRule.u(x) }

// GammaPropagate is Gamma for slices of values and standard deviations.
func GammaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaRule.propagate(value, stdDev, corr)
}

// LnGammaU is LnGamma for a measured input: the plain value and its standard deviation.
func LnGammaU(x Measured) Result { return lnGammaRule.u(x) }

// LnGammaPropagate is LnGamma for slices of values and standard deviations.
func LnGammaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnGammaRule.propagate(value, stdDev, corr)
}

// DigammaU is Digamma for a measured input: the plain value and its standard deviation.
func DigammaU(x Measured) Result { return digammaRule.u(x) }

// DigammaPropagate is Digamma for slices of values and standard deviations.
func DigammaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return digammaRule.propagate(value, stdDev, corr)
}

// TrigammaU is Trigamma for a measured input: the plain value and its standard deviation.
func TrigammaU(x Measured) Result { return trigammaRule.u(x) }

// TrigammaPropagate is Trigamma for slices of values and standard deviations.
func TrigammaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return trigammaRule.propagate(value, stdDev, corr)
}

// DilogU is Dilog for a measured input: the plain value and its standard deviation.
func DilogU(x Measured) Result { return dilogRule.u(x) }

// DilogPropagate is Dilog for slices of values and standard deviations.
func DilogPropagate(value, stdDev []float64, corr [][]float64) Result {
	return dilogRule.propagate(value, stdDev, corr)
}

// StruveH0U is StruveH0 for a measured input: the plain value and its standard deviation.
func StruveH0U(x Measured) Result { return struveH0Rule.u(x) }

// StruveH0Propagate is StruveH0 for slices of values and standard deviations.
func StruveH0Propagate(value, stdDev []float64, corr [][]float64) Result {
	return struveH0Rule.propagate(value, stdDev, corr)
}

// StruveH1U is StruveH1 for a measured input: the plain value and its standard deviation.
func StruveH1U(x Measured) Result { return struveH1Rule.u(x) }

// StruveH1Propagate is StruveH1 for slices of values and standard deviations.
func StruveH1Propagate(value, stdDev []float64, corr [][]float64) Result {
	return struveH1Rule.propagate(value, stdDev, corr)
}

// StruveL0U is StruveL0 for a measured input: the plain value and its standard deviation.
func StruveL0U(x Measured) Result { return struveL0Rule.u(x) }

// StruveL0Propagate is StruveL0 for slices of values and standard deviations.
func StruveL0Propagate(value, stdDev []float64, corr [][]float64) Result {
	return struveL0Rule.propagate(value, stdDev, corr)
}

// StruveL1U is StruveL1 for a measured input: the plain value and its standard deviation.
func StruveL1U(x Measured) Result { return struveL1Rule.u(x) }

// StruveL1Propagate is StruveL1 for slices of values and standard deviations.
func StruveL1Propagate(value, stdDev []float64, corr [][]float64) Result {
	return struveL1Rule.propagate(value, stdDev, corr)
}
