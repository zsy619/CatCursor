import AppKit
import SwiftUI

/// Telegram Desktop light theme.
///
/// Values come from the official `colors.palette`: white canvas, `#40A7E3`
/// accent, `#168ACD` links, `#999999` secondary text, and `#F1F1F1` hover.
enum TG {
    static let bg = Color.white
    static let bgOver = Color(nsColor: NSColor(hex: "F1F1F1"))
    static let ripple = Color(nsColor: NSColor(hex: "E5E5E5"))
    static let text = Color(nsColor: NSColor(hex: "222222"))
    static let secondary = Color(nsColor: NSColor(hex: "999999"))
    static let accent = Color(nsColor: NSColor(hex: "40A7E3"))
    static let accentOver = Color(nsColor: NSColor(hex: "39A5DB"))
    static let link = Color(nsColor: NSColor(hex: "168ACD"))
    static let selected = Color(nsColor: NSColor(hex: "419FD9"))
    static let lightHover = Color(nsColor: NSColor(hex: "E3F1FA"))
    static let sliderTrack = Color(nsColor: NSColor(hex: "E1EAEF"))
    static let danger = Color(nsColor: NSColor(hex: "D14E4E"))
    static let separator = Color(nsColor: NSColor(hex: "E8E8E8"))
    static let stage = Color(nsColor: NSColor(hex: "F4F7F9"))
    static let radius: CGFloat = 8

    static let nsBg = NSColor(hex: "FFFFFF")
    static let nsStage = NSColor(hex: "F4F7F9")
}

/// Primary and secondary buttons. Filled accent is the current choice;
/// otherwise the control is a light Telegram button with blue label.
struct Pill: ButtonStyle {
    var on = false
    var danger = false
    func makeBody(configuration c: Configuration) -> some View {
        c.label
            .font(.system(size: 13, weight: on ? .semibold : .medium))
            .lineLimit(1)
            .fixedSize()
            .padding(.horizontal, 12)
            .frame(height: 30)
            .background(
                RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                    .fill(fill(pressed: c.isPressed))
            )
            .foregroundStyle(danger ? TG.danger : (on ? Color.white : TG.link))
            .contentShape(RoundedRectangle(cornerRadius: TG.radius, style: .continuous))
    }

    private func fill(pressed: Bool) -> Color {
        if on { return pressed ? TG.accentOver : TG.accent }
        if danger { return pressed ? Color(nsColor: NSColor(hex: "F4C3C2")) : Color(nsColor: NSColor(hex: "FCDFDE")) }
        return pressed ? TG.lightHover : TG.bgOver
    }
}

struct TGSectionTitle: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text)
            .font(.system(size: 13, weight: .semibold))
            .foregroundStyle(TG.link)
            .padding(.top, 4)
    }
}

struct TGNote: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text)
            .font(.system(size: 13))
            .foregroundStyle(TG.secondary)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct TGField: ViewModifier {
    func body(content: Content) -> some View {
        content
            .textFieldStyle(.plain)
            .font(.system(size: 13))
            .padding(.horizontal, 10)
            .frame(height: 30)
            .background(RoundedRectangle(cornerRadius: TG.radius, style: .continuous).fill(TG.bgOver))
    }
}

extension View {
    func tgField() -> some View { modifier(TGField()) }

    /// Settings controls follow Telegram: switches, accent sliders, 13pt labels.
    func tgControls() -> some View {
        self
            .font(.system(size: 13))
            .foregroundStyle(TG.text)
            .toggleStyle(.switch)
            .tint(TG.accent)
            .controlSize(.small)
    }
}
