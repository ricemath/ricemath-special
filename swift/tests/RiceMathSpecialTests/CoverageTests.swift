import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The names of the functions in the C headers, read when the test runs.
    func headerNames() throws -> [String] {
        var names: [String] = []
        let pattern = try NSRegularExpression(
            pattern: #"^[ \t]*(?:const )?[A-Za-z_0-9]+[ \t]*\*?[ \t]*(rm_special_[a-z0-9_]+)\("#,
            options: [.anchorsMatchLines])
        for header in ["capi/include/ricemath_special.h", "capi/include/ricemath_special_uncertain.h"] {
            var text = try readText(header)
            while let open = text.range(of: "/*"),
                let close = text.range(of: "*/", range: open.upperBound..<text.endIndex)
            {
                text.removeSubrange(open.lowerBound..<close.upperBound)
            }
            let whole = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: whole) {
                if let range = Range(match.range(at: 1), in: text) { names.append(String(text[range])) }
            }
        }
        return names
    }

    func wrapperSource() throws -> String {
        let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathSpecial")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
        return try files.map { try readText("swift/Sources/RiceMathSpecial/\($0)") }
            .joined(separator: "\n")
    }

    func notInPackage() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line needs a function, a tab and a reason: \(line)")
            if parts.count == 2 { out[parts[0]] = parts[1] }
        }
        return out
    }

    // Scenario: every function of the headers has a call in the wrapper or a reason.
    func testEveryFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let source = try wrapperSource()
        let reasons = try notInPackage()
        var missing: [String] = []
        for name in names where !source.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for (name, reason) in reasons {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names an unknown function: \(name)")
            XCTAssertFalse(reason.isEmpty, "no reason for \(name)")
            XCTAssertFalse(source.contains("\(name)("), "\(name) has a call and a reason")
        }
        print("coverage: \(names.count) header functions checked")
    }
}
