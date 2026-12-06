import XCTest
@testable import DroidCoreApp

@MainActor
final class DeviceManagerTests: XCTestCase {
    func testFilterFavorites() {
        let m = DeviceManager()
        m.addMockDevices()
        m.filter = .favorites
        XCTAssertTrue(m.filteredDevices.allSatisfy { $0.isFavorite })
    }

    func testSearch() {
        let m = DeviceManager()
        m.addMockDevices()
        m.searchQuery = "Pixel"
        XCTAssertEqual(m.filteredDevices.count, 1)
    }

    func testGrouping() {
        let m = DeviceManager()
        m.addMockDevices()
        XCTAssertFalse(m.groupedDevices.isEmpty)
    }

    func testToggleFavorite() {
        let m = DeviceManager()
        m.addMockDevices()
        let d = m.devices[1]
        let before = d.isFavorite
        m.toggleFavorite(d)
        XCTAssertEqual(m.devices[1].isFavorite, !before)
    }
}
