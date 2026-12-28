// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathSpecial

extension Special {
    public static func gammaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnGammaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_gamma_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnGammaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_gamma_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func digammaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_digamma_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func digammaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_digamma_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func trigammaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_trigamma_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func trigammaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_trigamma_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfc_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfc_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcxPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfcx_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcxPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfcx_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dawsonPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dawson_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dawsonPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dawson_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfInvPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erf_inv_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfInvPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erf_inv_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcInvPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfc_inv_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfcInvPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfc_inv_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnBetaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_beta_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnBetaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_beta_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaRatioPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_ratio_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaRatioPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_ratio_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func pochhammerPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_pochhammer_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func pochhammerPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_pochhammer_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaPPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_p_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaPPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_p_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaQPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_q_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaQPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_q_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaPInvPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_p_inv_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaPInvPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_p_inv_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaQInvPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_q_inv_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func gammaQInvPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_gamma_q_inv_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncInvPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_inv_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncInvPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_inv_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfiPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfi_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func erfiPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_erfi_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnErfcPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_erfc_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnErfcPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_erfc_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalCdfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_cdf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalCdfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_cdf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnNormalCdfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_normal_cdf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnNormalCdfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_normal_cdf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalQuantilePropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_quantile_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalQuantilePropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_quantile_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalQuantileUpperPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_quantile_upper_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func normalQuantileUpperPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_normal_quantile_upper_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnNormalQuantilePropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_normal_quantile_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnNormalQuantilePropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_normal_quantile_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func binomialPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_binomial_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func binomialPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_binomial_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnBinomialPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_binomial_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnBinomialPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_binomial_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnPochhammerPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_pochhammer_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func lnPochhammerPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_ln_pochhammer_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncCPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_c_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func betaIncCPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_beta_inc_c_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func studentTCdfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_student_t_cdf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func studentTCdfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_student_t_cdf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fCdfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_f_cdf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fCdfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_f_cdf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fSfPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_f_sf_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fSfPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_f_sf_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintE1Propagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_e1_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintE1PropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_e1_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func hurwitzZetaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_hurwitz_zeta_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func hurwitzZetaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_hurwitz_zeta_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func zetaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_zeta_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func zetaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_zeta_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func zetacPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_zetac_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func zetacPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_zetac_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dilogPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dilog_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dilogPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dilog_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dirichletEtaPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dirichlet_eta_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func dirichletEtaPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_dirichlet_eta_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveH0Propagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_h0_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveH0PropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_h0_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveH1Propagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_h1_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveH1PropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_h1_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveL0Propagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_l0_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveL0PropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_l0_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveL1Propagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_l1_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func struveL1PropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_struve_l1_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sinIntegralPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sin_integral_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sinIntegralPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sin_integral_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func cosIntegralPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_cos_integral_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func cosIntegralPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_cos_integral_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sinhIntegralPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sinh_integral_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sinhIntegralPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sinh_integral_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func coshIntegralPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_cosh_integral_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func coshIntegralPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_cosh_integral_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEinPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ein_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEinPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ein_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEiPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ei_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEiPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ei_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEiScaledPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ei_scaled_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEiScaledPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_ei_scaled_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logIntegralPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log_integral_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logIntegralPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log_integral_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logIntegralOffsetPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log_integral_offset_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logIntegralOffsetPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log_integral_offset_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fresnelCPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fresnel_c_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fresnelCPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fresnel_c_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fresnelSPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fresnel_s_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fresnelSPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fresnel_s_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func log1pexpPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log1pexp_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func log1pexpPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_log1pexp_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logitPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_logit_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func logitPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_logit_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expitPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expit_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expitPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expit_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sincPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sinc_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func sincPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_sinc_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func exprelPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_exprel_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func exprelPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_exprel_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func xlogyPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_xlogy_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func xlogyPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_xlogy_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func polylogPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_polylog_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func polylogPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_polylog_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fermiDiracPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fermi_dirac_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func fermiDiracPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_fermi_dirac_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func boseEinsteinPropagate(_ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_bose_einstein_propagate(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func boseEinsteinPropagateFloat(_ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 2 else {
            throw invalidInput("inputs", "this call needs exactly 2 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 2)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_bose_einstein_propagate_f32(ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func binomialCdfPropagate(_ k: Double, _ n: Double, _ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_binomial_cdf_propagate(k, n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func binomialCdfPropagate(_ k: Float, _ n: Float, _ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 3 else {
            throw invalidInput("inputs", "this call needs exactly 3 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 3)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_binomial_cdf_propagate_f32(k, n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEnPropagate(_ n: UInt32, _ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_en_propagate(n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func expintEnPropagateFloat(_ n: UInt32, _ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_expint_en_propagate_f32(n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func polygammaPropagate(_ n: UInt32, _ inputs: [Measured], correlation: [Double]? = nil) throws -> Propagation {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out()
        var rmGrad = [Double](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Double]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_polygamma_propagate(n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return Propagation(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }

    public static func polygammaPropagateFloat(_ n: UInt32, _ inputs: [MeasuredFloat], correlation: [Float]? = nil) throws -> PropagationFloat {
        guard inputs.count == 1 else {
            throw invalidInput("inputs", "this call needs exactly 1 inputs")
        }
        if let matrix = correlation, matrix.count != inputs.count * inputs.count {
            throw invalidInput("correlation", "the matrix must have n * n values")
        }
        let rmIn = inputs.map { rm_measured_f32(value: $0.value, std_dev: $0.stdDev) }
        var rmOut = rm_measured_out_f32()
        var rmGrad = [Float](repeating: 0, count: 1)
        let rmCorr = correlation ?? [Float]()
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in
            rmCorr.withUnsafeBufferPointer { cp in
                rmGrad.withUnsafeMutableBufferPointer { gp in
                    rm_special_polygamma_propagate_f32(n, ip.baseAddress, correlation == nil ? nil : cp.baseAddress, &rmOut, gp.baseAddress, &rmDetail)
                }
            }
        }
        try check(rmCode, rmDetail)
        return PropagationFloat(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,
            gradient: rmGrad.map { Double($0) })
    }
}
