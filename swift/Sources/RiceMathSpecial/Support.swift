// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathSpecial

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case invalidCorrelation = 7
    case unavailable = 8
}

/// An error of the library: the kind, the input that caused it and the reason.
public struct SpecialError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    /// The position of the input, starting at 0, or nil when no input is named.
    public let position: Int?
    public let field: String
    public let reason: String
    public let code: Int32

    init(kind: ErrorKind, position: Int?, field: String, reason: String, code: Int32) {
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        self.code = code
    }

    init(code: Int32, detail: rm_special_error_detail) {
        let raw = rm_special_error_kind(code)
        let high = Int(code) >> 8
        self.init(
            kind: ErrorKind(rawValue: raw) ?? .unknownError,
            position: high > 0 ? high - 1 : nil,
            field: text(detail.field),
            reason: text(detail.reason),
            code: code)
    }

    public var description: String {
        "\(kind) (\(field)): \(reason)"
    }
}

/// A value with a standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    /// A value with no uncertainty.
    public static func exact(_ value: Double) -> Measured { Measured(value, stdDev: 0) }
}

/// A value with a standard deviation, in float precision.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    public static func exact(_ value: Float) -> MeasuredFloat { MeasuredFloat(value, stdDev: 0) }
}

/// The result of a call with measured inputs.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let noteCode: Int32
    /// The text of the note, or nil when there is nothing to report.
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// The result of a call with measured inputs, in float precision.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let noteCode: Int32
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// A measured result with the partial derivatives of the value.
public struct Propagation: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let noteCode: Int32
    public let gradient: [Double]
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// A measured result with the partial derivatives of the value, in float precision.
public struct PropagationFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let noteCode: Int32
    public let gradient: [Double]
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// The functions of the library.
public enum Special {
    /// The version text of the C library.
    public static var version: String { String(cString: rm_special_version()) }

    /// The kind of an error code.
    public static func errorKind(_ code: Int32) -> Int32 { rm_special_error_kind(code) }

    /// The name of the kind of an error code.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_special_error_kind_name(code))
    }

    /// The text of a note code.
    public static func noteText(_ code: Int32) -> String {
        String(cString: rm_special_note_text(code))
    }
}

func check(_ code: Int32, _ detail: rm_special_error_detail) throws {
    if code != 0 { throw SpecialError(code: code, detail: detail) }
}

func invalidInput(_ field: String, _ reason: String) -> SpecialError {
    SpecialError(kind: .invalidInput, position: nil, field: field, reason: reason, code: 1)
}

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self) }
}
