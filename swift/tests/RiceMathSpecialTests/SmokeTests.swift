import Dispatch
import Foundation
import XCTest
@testable import RiceMathSpecial

final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add(_ n: Int) {
        lock.lock()
        count += n
        lock.unlock()
    }
    var value: Int {
        lock.lock()
        defer { lock.unlock() }
        return count
    }
}

final class SmokeTests: XCTestCase {
    func testPlainDoubleAndFloat() throws {
        XCTAssertEqual(try Special.gamma(5.0), 24.0, accuracy: 1e-12)
        XCTAssertEqual(try Special.gamma(Float(5)), 24.0, accuracy: 1e-4)
        XCTAssertEqual(try Special.erf(0.0), 0.0)
        XCTAssertEqual(try Special.beta(2.0, 3.0), 1.0 / 12.0, accuracy: 1e-14)
        XCTAssertFalse(Special.version.isEmpty)
    }

    func testManyOutputsArraysAndFill() throws {
        let f = try Special.fresnel(1.0)
        XCTAssertEqual(f.outA, 0.43825914739035476, accuracy: 1e-12)
        XCTAssertEqual(f.outB, 0.7798934003768228, accuracy: 1e-12)
        XCTAssertEqual(try Special.logsumexp([0.0, 0.0]), log(2.0), accuracy: 1e-14)
        XCTAssertEqual(try Special.besselJFill(1.0, count: 3).count, 3)
        XCTAssertThrowsError(try Special.logsumexpWeighted([1.0], [1.0, 2.0]))
    }

    func testErrorNamesInputAndReason() {
        XCTAssertThrowsError(try Special.erfInv(1.5)) { error in
            guard let e = error as? SpecialError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.field.isEmpty)
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertTrue(e.description.contains(e.field))
            XCTAssertTrue(e.description.contains(e.reason))
        }
        XCTAssertThrowsError(try Special.gamma(0.0)) { error in
            XCTAssertEqual((error as? SpecialError)?.kind, .noValue)
        }
    }

    func testMeasuredAndPropagate() throws {
        let r = try Special.erf(Measured(0.3, stdDev: 0.01))
        XCTAssertEqual(r.value, try Special.erf(0.3), accuracy: 1e-14)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertNil(r.note)
        let p = try Special.erfPropagate([Measured(0.3, stdDev: 0.01)])
        XCTAssertEqual(p.gradient.count, 1)
        XCTAssertThrowsError(try Special.erf(Measured(0.3, stdDev: -1))) { error in
            XCTAssertEqual((error as? SpecialError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try Special.erfPropagate([])) { error in
            XCTAssertEqual((error as? SpecialError)?.kind, .invalidInput)
        }
        let f = try Special.erf(MeasuredFloat(0.3, stdDev: 0.01))
        XCTAssertEqual(Double(f.value), r.value, accuracy: 1e-5)
    }

    func testFourThreads() throws {
        let done = Counter()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            for i in 0..<2000 {
                let x = 1.0 + Double(i % 50) / 10.0 + Double(index)
                if let v = try? Special.gamma(x), v > 0 { done.add(1) }
                if (try? Special.erfInv(2.0)) == nil { done.add(1) }
            }
        }
        XCTAssertEqual(done.value, 4 * 2000 * 2)
    }
}
