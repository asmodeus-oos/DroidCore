import SwiftUI

enum DroidSpacing {
    static let xs: CGFloat = 4
    static let sm: CGFloat = 8
    static let md: CGFloat = 12
    static let lg: CGFloat = 16
    static let xl: CGFloat = 20
    static let xxl: CGFloat = 24
    static let xxxl: CGFloat = 32
}

enum DroidRadius {
    static let sm: CGFloat = 8
    static let md: CGFloat = 12
    static let lg: CGFloat = 16
    static let xl: CGFloat = 20
}

enum DroidFont {
    static let title = Font.system(.title, design: .default).weight(.bold)
    static let body = Font.system(.body, design: .default)
    static let mono = Font.system(.body, design: .monospaced)
}
