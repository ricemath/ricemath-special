// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathSpecial

public struct LogsumexpWeightedResult: Sendable, Equatable {
    public let value: Double
    public let sign: Double
}

public struct LogsumexpWeightedResultFloat: Sendable, Equatable {
    public let value: Float
    public let sign: Float
}

extension Special {
    public static func logsumexp(_ x: [Double]) throws -> Double {
        var rmOut = 0 as Double
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = x.withUnsafeBufferPointer { xp in
            rm_special_logsumexp(xp.baseAddress, UInt64(x.count), &rmOut, &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func logsumexpFloat(_ x: [Float]) throws -> Float {
        var rmOut = 0 as Float
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = x.withUnsafeBufferPointer { xp in
            rm_special_logsumexp_f32(xp.baseAddress, UInt64(x.count), &rmOut, &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func logsumexpWeighted(_ x: [Double], _ w: [Double]) throws -> LogsumexpWeightedResult {
        guard x.count == w.count else {
            throw invalidInput("w", "the arrays must have the same length")
        }
        var rmOut0 = 0 as Double
        var rmOut1 = 0 as Double
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = x.withUnsafeBufferPointer { xp in
            w.withUnsafeBufferPointer { wp in
                rm_special_logsumexp_weighted(xp.baseAddress, wp.baseAddress, UInt64(x.count),
                    &rmOut0, &rmOut1, &rmDetail)
            }
        }
        try check(rmCode, rmDetail)
        return LogsumexpWeightedResult(value: rmOut0, sign: rmOut1)
    }

    public static func logsumexpWeightedFloat(_ x: [Float], _ w: [Float]) throws -> LogsumexpWeightedResultFloat {
        guard x.count == w.count else {
            throw invalidInput("w", "the arrays must have the same length")
        }
        var rmOut0 = 0 as Float
        var rmOut1 = 0 as Float
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = x.withUnsafeBufferPointer { xp in
            w.withUnsafeBufferPointer { wp in
                rm_special_logsumexp_weighted_f32(xp.baseAddress, wp.baseAddress, UInt64(x.count),
                    &rmOut0, &rmOut1, &rmDetail)
            }
        }
        try check(rmCode, rmDetail)
        return LogsumexpWeightedResultFloat(value: rmOut0, sign: rmOut1)
    }

    public static func besselJFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_j_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselJFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_j_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselYFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_y_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselYFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_y_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselIFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_i_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselIFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_i_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselIeFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_ie_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselIeFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_ie_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselKFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_k_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselKFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_k_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselKeFill(_ x: Double, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_ke_fill(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselKeFill(_ x: Float, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_ke_fill_f32(x, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyAiZeros(count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_ai_zeros(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyAiZerosFloat(count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_ai_zeros_f32(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyAipZeros(count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_aip_zeros(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyAipZerosFloat(count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_aip_zeros_f32(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyBiZeros(count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_bi_zeros(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyBiZerosFloat(count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_bi_zeros_f32(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyBipZeros(count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_bip_zeros(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func airyBipZerosFloat(count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_airy_bip_zeros_f32(op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselJZeros(_ n: UInt32, count: Int) throws -> [Double] {
        var rmOut = [Double](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_j_zeros(n, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }

    public static func besselJZerosFloat(_ n: UInt32, count: Int) throws -> [Float] {
        var rmOut = [Float](repeating: 0, count: count)
        var rmDetail = rm_special_error_detail()
        let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in
            rm_special_bessel_j_zeros_f32(n, op.baseAddress, UInt64(count), &rmDetail)
        }
        try check(rmCode, rmDetail)
        return rmOut
    }
}
