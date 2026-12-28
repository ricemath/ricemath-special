import XCTest
@testable import RiceMathSpecial

final class SmokeTests: XCTestCase {
    func testGamma() throws {
        XCTAssertEqual(try Special.gamma(5.0), 24.0, accuracy: 1e-12)
    }
}
