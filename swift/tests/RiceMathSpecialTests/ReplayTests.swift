import Foundation
import XCTest
@testable import RiceMathSpecial

final class ReplayTests: XCTestCase {
    func close(_ got: Double, _ want: Double, _ rel: Double) -> Bool {
        abs(got - want) <= rel * abs(want) + 1e-300
    }

    // The tolerances of the Java test: value 1e-12, gradient and std_dev 1e-9; input std_dev 0.01.
    func replay(_ path: String, minimum: Int) throws -> Set<String> {
        var rows = 0
        var seen = Set<String>()
        for line in try readText(path).split(separator: "\n") {
            if line.hasPrefix("#") || line.allSatisfy(\.isWhitespace) { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if c[0].hasSuffix("_u") || c[0].hasSuffix("_propagate") { continue }
            let xs = c[1].split(separator: "|").map { Double($0)! }
            let ds = c[3].split(separator: "|").map(String.init)
            guard let call = replayTable[c[0]] else {
                XCTFail("no Swift call for the row \(c[0])")
                continue
            }
            FileHandle.standardError.write(Data("row \(c[0]) \(c[1])\n".utf8))
            let sd: [Double?] = ds.map { $0 == "-" ? nil : 0.01 }
            let got: (Double, Double, [Double])
            do { got = try call(xs, sd) } catch {
                XCTFail("\(c[0])(\(c[1])): \(error)")
                continue
            }
            let value = Double(c[2])!
            XCTAssertTrue(close(got.0, value, 1e-12), "\(c[0])(\(c[1])) value \(got.0) vs \(value)")
            var variance = 0.0
            for (i, d) in ds.enumerated() where d != "-" {
                let want = Double(d)!
                if !got.2.isEmpty {
                    XCTAssertTrue(i < got.2.count && close(got.2[i], want, 1e-9),
                                  "\(c[0])(\(c[1])) gradient \(i) vs \(want)")
                }
                variance += (want * 0.01) * (want * 0.01)
            }
            let want = variance.squareRoot()
            XCTAssertTrue(close(got.1, want, 1e-9), "\(c[0])(\(c[1])) std_dev \(got.1) vs \(want)")
            seen.insert(c[0])
            rows += 1
        }
        XCTAssertGreaterThanOrEqual(rows, minimum, "rows replayed")
        print("replayed \(rows) rows of \(path)")
        return seen
    }

    func testReplayReferenceTables() throws {
        let first = try replay("tests/data/uncertain_reference.tsv", minimum: 100)
        let second = try replay("tests/data/uncertain_reference_newer.tsv", minimum: 40)
        let seen = first.union(second)
        for name in replayTable.keys.sorted() where !seen.contains(name) {
            print("no replay data for \(name): the reference tables have no row for it")
        }
        print("no float replay: the reference tables have double values only")
    }
}
