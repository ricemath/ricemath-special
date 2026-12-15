package special

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"reflect"
	"regexp"
	"strconv"
	"testing"
)

// readmeFunctions maps the call text of a README example to the function that the example calls.
var readmeFunctions = map[string]any{
	"Beta":                         Beta[float64],
	"Beta[float32]":                Beta[float32],
	"LnBeta":                       LnBeta[float64],
	"LnBeta[float32]":              LnBeta[float32],
	"BetaIncInv":                   BetaIncInv[float64],
	"BetaIncInv[float32]":          BetaIncInv[float32],
	"Erf":                          Erf[float64],
	"Erf[float32]":                 Erf[float32],
	"Erfc":                         Erfc[float64],
	"Erfc[float32]":                Erfc[float32],
	"ErfInv":                       ErfInv[float64],
	"ErfInv[float32]":              ErfInv[float32],
	"ErfcInv":                      ErfcInv[float64],
	"ErfcInv[float32]":             ErfcInv[float32],
	"NormalQuantile":               NormalQuantile[float64],
	"NormalQuantile[float32]":      NormalQuantile[float32],
	"NormalQuantileUpper":          NormalQuantileUpper[float64],
	"NormalQuantileUpper[float32]": NormalQuantileUpper[float32],
	"LnNormalQuantile":             LnNormalQuantile[float64],
	"LnNormalQuantile[float32]":    LnNormalQuantile[float32],
	"Erfcx":                        Erfcx[float64],
	"Erfcx[float32]":               Erfcx[float32],
	"Dawson":                       Dawson[float64],
	"Dawson[float32]":              Dawson[float32],
	"Erfi":                         Erfi[float64],
	"Erfi[float32]":                Erfi[float32],
	"LnErfc":                       LnErfc[float64],
	"LnErfc[float32]":              LnErfc[float32],
	"NormalCdf":                    NormalCdf[float64],
	"NormalCdf[float32]":           NormalCdf[float32],
	"LnNormalCdf":                  LnNormalCdf[float64],
	"LnNormalCdf[float32]":         LnNormalCdf[float32],
	"Gamma":                        Gamma[float64],
	"Gamma[float32]":               Gamma[float32],
	"LnGamma":                      LnGamma[float64],
	"LnGamma[float32]":             LnGamma[float32],
	"GammaSign":                    GammaSign[float64],
	"GammaSign[float32]":           GammaSign[float32],
	"GammaPInv":                    GammaPInv[float64],
	"GammaPInv[float32]":           GammaPInv[float32],
	"GammaQInv":                    GammaQInv[float64],
	"GammaQInv[float32]":           GammaQInv[float32],
	"GammaRatio":                   GammaRatio[float64],
	"GammaRatio[float32]":          GammaRatio[float32],
	"Pochhammer":                   Pochhammer[float64],
	"Pochhammer[float32]":          Pochhammer[float32],
	"Binomial":                     Binomial[float64],
	"Binomial[float32]":            Binomial[float32],
	"LnBinomial":                   LnBinomial[float64],
	"LnBinomial[float32]":          LnBinomial[float32],
	"LnPochhammer":                 LnPochhammer[float64],
	"LnPochhammer[float32]":        LnPochhammer[float32],
	"BetaInc":                      BetaInc[float64],
	"BetaInc[float32]":             BetaInc[float32],
	"BetaIncC":                     BetaIncC[float64],
	"BetaIncC[float32]":            BetaIncC[float32],
	"StudentTCdf":                  StudentTCdf[float64],
	"StudentTCdf[float32]":         StudentTCdf[float32],
	"FCdf":                         FCdf[float64],
	"FCdf[float32]":                FCdf[float32],
	"FSf":                          FSf[float64],
	"FSf[float32]":                 FSf[float32],
	"BinomialCdf":                  BinomialCdf[float64],
	"BinomialCdf[float32]":         BinomialCdf[float32],
	"ExpintEn":                     ExpintEn[float64],
	"ExpintEn[float32]":            ExpintEn[float32],
	"ExpintE1":                     ExpintE1[float64],
	"ExpintE1[float32]":            ExpintE1[float32],
	"GammaP":                       GammaP[float64],
	"GammaP[float32]":              GammaP[float32],
	"GammaQ":                       GammaQ[float64],
	"GammaQ[float32]":              GammaQ[float32],
	"Digamma":                      Digamma[float64],
	"Digamma[float32]":             Digamma[float32],
	"Trigamma":                     Trigamma[float64],
	"Trigamma[float32]":            Trigamma[float32],
	"Polygamma":                    Polygamma[float64],
	"Polygamma[float32]":           Polygamma[float32],
	"HurwitzZeta":                  HurwitzZeta[float64],
	"HurwitzZeta[float32]":         HurwitzZeta[float32],
	"Zeta":                         Zeta[float64],
	"Zeta[float32]":                Zeta[float32],
	"Zetac":                        Zetac[float64],
	"Zetac[float32]":               Zetac[float32],
	"Dilog":                        Dilog[float64],
	"Dilog[float32]":               Dilog[float32],
	"DirichletEta":                 DirichletEta[float64],
	"DirichletEta[float32]":        DirichletEta[float32],
}

// readmeCallName returns the key of readmeFunctions and the arguments of the call in a README example.
func readmeCallName(t *testing.T, call *ast.CallExpr) (string, []ast.Expr) {
	t.Helper()
	switch fun := call.Fun.(type) {
	case *ast.SelectorExpr:
		return fun.Sel.Name, call.Args
	case *ast.IndexExpr:
		if sel, ok := fun.X.(*ast.SelectorExpr); ok {
			return sel.Sel.Name + "[float32]", call.Args
		}
	}
	t.Fatalf("README.md: unexpected call %T", call.Fun)
	return "", nil
}

func readmeArgument(t *testing.T, expr ast.Expr, want reflect.Type) reflect.Value {
	t.Helper()
	text := ""
	switch e := expr.(type) {
	case *ast.BasicLit:
		text = e.Value
	case *ast.UnaryExpr:
		lit, ok := e.X.(*ast.BasicLit)
		if !ok || e.Op != token.SUB {
			t.Fatalf("README.md: unexpected argument %T", expr)
		}
		text = "-" + lit.Value
	default:
		t.Fatalf("README.md: unexpected argument %T", expr)
	}
	number, err := strconv.ParseFloat(text, 64)
	if err != nil {
		t.Fatal(err)
	}
	return reflect.ValueOf(number).Convert(want)
}

// Given each function example of go/README.md, when the call is replayed, then its printed result equals the text block after it.
func TestReadmeFunctionExamplesReplay(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	pattern := regexp.MustCompile("(?s)```go\nvalue, _ := ([^\n]*)\nfmt\\.Printf\\(\"%\\.10g\\\\n\", value\\)\n```\n\n```text\n(.*?)```")
	found := pattern.FindAllStringSubmatch(readme, -1)
	for _, match := range found {
		expr, err := parser.ParseExpr(match[1])
		if err != nil {
			t.Fatalf("README.md: %q: %v", match[1], err)
		}
		call, ok := expr.(*ast.CallExpr)
		if !ok {
			t.Fatalf("README.md: %q is not a call", match[1])
		}
		name, args := readmeCallName(t, call)
		function, ok := readmeFunctions[name]
		if !ok {
			t.Fatalf("README.md: unknown function %q", name)
		}
		fn := reflect.ValueOf(function)
		if fn.Type().NumIn() != len(args) {
			t.Fatalf("README.md: %q has %d arguments, want %d", match[1], len(args), fn.Type().NumIn())
		}
		in := make([]reflect.Value, len(args))
		for i, arg := range args {
			in[i] = readmeArgument(t, arg, fn.Type().In(i))
		}
		out := fn.Call(in)
		if err, isErr := out[1].Interface().(error); isErr && err != nil {
			t.Errorf("README.md: %q returned %v", match[1], err)
		}
		if got := fmt.Sprintf("%.10g\n", out[0].Interface()); got != match[2] {
			t.Errorf("README.md: %q printed %q, the page shows %q", match[1], got, match[2])
		}
	}
	if len(found) != len(readmeFunctions)/2+1 {
		t.Errorf("README.md: %d function examples, want %d", len(found), len(readmeFunctions)/2+1)
	}
}
