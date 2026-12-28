import RiceMathSpecial

// A plain call.
let g = try Special.gamma(5.0)
print("gamma(5) = \(g)")

// A call with a value and a standard deviation.
let r = try Special.erf(Measured(0.5, stdDev: 0.01))
print("erf(0.5) = \(r.value) with standard deviation \(r.stdDev)")
print("note: \(r.note ?? "none")")

// An error: the input is outside the range of the function.
do {
    _ = try Special.erfInv(1.5)
} catch let error as SpecialError {
    print("kind: \(error.kind)")
    print("input: \(error.field)")
}
