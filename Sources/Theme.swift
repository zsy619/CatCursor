import AppKit
import SwiftUI

/// Telegram Desktop's design tokens.
///
/// The values come from Telegram's own source: the `lib_ui` submodule's
/// `ui/colors.palette` and `ui/basic.style`. They are not an approximation
/// of Telegram's look, they are Telegram's numbers.
///
/// The colours are values rather than constants, so that the whole palette
/// can be swapped over at once when the appearance changes. Telegram's dark
/// theme is not a second design: it is the same design with the canvas
/// turned dark, so every colour has to move together, or the interface ends
/// up half light and half dark.
enum TG {
    // MARK: - The accents everything else is derived from

    /// A signal that the palette has changed.
    ///
    /// The colours are plain stored values rather than published ones, so
    /// SwiftUI has no way of knowing that they moved. This is the signal
    /// that tells every view to draw itself again.
    final class Bus: ObservableObject {
        func fire() { objectWillChange.send() }
    }
    /// The bus every view that draws with the palette watches.
    static let bus = Bus()

    /// The brand blue, which Telegram calls `windowBgActive`.
    static let accentHex = "40A7E3"
    /// The link blue, `windowActiveTextFg`.
    static let linkHex = "168ACD"

    /// Whether the dark palette is in use.
    static var isDark = false

    /// The palette currently in force.
    static var token = Palette.light

    /// Swaps the whole palette over.
    static func apply(dark: Bool) {
        isDark = dark
        let p = dark ? Palette.dark : Palette.light
        token = p
        bg = Color(nsColor: NSColor(hex: p.bg))
        bgOver = Color(nsColor: NSColor(hex: p.bgOver))
        bgRipple = Color(nsColor: NSColor(hex: p.bgRipple))
        text = Color(nsColor: NSColor(hex: p.text))
        body = Color(nsColor: NSColor(hex: p.body))
        secondary = Color(nsColor: NSColor(hex: p.secondary))
        secondaryOver = Color(nsColor: NSColor(hex: p.secondaryOver))
        accent = Color(nsColor: NSColor(hex: p.accent))
        accentOver = Color(nsColor: NSColor(hex: p.accentOver))
        accentRipple = Color(nsColor: NSColor(hex: p.accentRipple))
        link = Color(nsColor: NSColor(hex: p.link))
        separator = Color(nsColor: NSColor(hex: p.separator))
        focus = Color(nsColor: NSColor(hex: p.focus))
        danger = Color(nsColor: NSColor(hex: p.danger))
        dangerOver = Color(nsColor: NSColor(hex: p.dangerOver))
        dangerRipple = Color(nsColor: NSColor(hex: p.dangerRipple))
        lightHover = Color(nsColor: NSColor(hex: p.lightHover))
        lightRipple = Color(nsColor: NSColor(hex: p.lightRipple))
        onAccent = Color(nsColor: NSColor(hex: p.onAccent))
        stage = Color(nsColor: NSColor(hex: p.stageBg))
        shadow = Color(nsColor: NSColor(hex: p.shadow))
        sliderTrack = Color(nsColor: NSColor(hex: p.bgOver))
        nsBg = NSColor(hex: p.bg)
        nsStage = NSColor(hex: p.stageBg)
        bus.fire()
    }

    // MARK: - The palette

    /// `windowBg`.
    static var bg = Color.white
    /// `windowBgOver`: the hover background.
    static var bgOver = Color(nsColor: NSColor(hex: "F1F1F1"))
    /// `windowBgRipple`: the pressed background.
    static var bgRipple = Color(nsColor: NSColor(hex: "E5E5E5"))
    /// `windowBoldFg`.
    static var text = Color(nsColor: NSColor(hex: "222222"))
    /// `windowFg`: the plain body text.
    static var body = Color(nsColor: NSColor(hex: "000000"))
    /// `windowSubTextFg`.
    static var secondary = Color(nsColor: NSColor(hex: "999999"))
    /// `windowSubTextFgOver`: secondary text under the pointer.
    static var secondaryOver = Color(nsColor: NSColor(hex: "919191"))
    /// `windowBgActive`.
    static var accent = Color(nsColor: NSColor(hex: accentHex))
    /// `activeButtonBgOver`.
    static var accentOver = Color(nsColor: NSColor(hex: "39A5DB"))
    /// `activeButtonBgRipple`.
    static var accentRipple = Color(nsColor: NSColor(hex: "2095D0"))
    /// `windowActiveTextFg`.
    static var link = Color(nsColor: NSColor(hex: linkHex))
    /// `windowFgActive`: the text on an accent background.
    static var onAccent = Color.white
    /// `boxDividerBg`, which is `windowBgOver`.
    static var separator = Color(nsColor: NSColor(hex: "F1F1F1"))
    /// `activeLineFg`: the focus ring.
    static var focus = Color(nsColor: NSColor(hex: "37A1DE"))
    /// `attentionButtonFg`.
    static var danger = Color(nsColor: NSColor(hex: "D14E4E"))
    /// `attentionButtonBgOver`.
    static var dangerOver = Color(nsColor: NSColor(hex: "FCDFDE"))
    /// `attentionButtonBgRipple`.
    static var dangerRipple = Color(nsColor: NSColor(hex: "F4C3C2"))
    /// The light button's hover, `lightButtonBgOver`.
    static var lightHover = Color(nsColor: NSColor(hex: "E3F1FA"))
    /// The light button's press, `lightButtonBgRipple`.
    static var lightRipple = Color(nsColor: NSColor(hex: "C9E4F6"))
    /// The track a slider runs in.
    static var sliderTrack = Color(nsColor: NSColor(hex: "E1EAEF"))
    /// `shadowFg`.
    static var shadow = Color(nsColor: NSColor(hex: "00000018"))

    // MARK: - Metrics, from `basic.style`

    /// `roundRadiusLarge`.
    static let radius: CGFloat = 6
    /// `roundRadiusSmall`.
    static let radiusSmall: CGFloat = 3
    /// `defaultVerticalListSkip`.
    static let listSkip: CGFloat = 6
    /// The base size, `fsize: 13px`.
    static let fontSize: CGFloat = 13
    /// The height of an input field.
    static let fieldHeight: CGFloat = 30
    /// The height of a button.
    static let buttonHeight: CGFloat = 30

    // MARK: - The stage the character is drawn on

    /// The stage is a soft wash so the pet's outline reads against it.
    static var stage = Color(nsColor: NSColor(hex: "F4F7F9"))

    // MARK: - AppKit colours

    static var nsBg = NSColor(hex: "FFFFFF")
    static var nsStage = NSColor(hex: "F4F7F9")
}

/// Primary and secondary buttons. Filled accent is the current choice;
/// otherwise the control is a light Telegram button with blue label.
///
/// The three states come straight from Telegram's palette: the resting
/// background, `lightButtonBgOver` under the pointer and `lightButtonBgRipple`
/// while it is held down. A button that does not react to the pointer reads
/// as a picture of a button, so the hover state is not optional.
struct Pill: ButtonStyle {
    var on = false
    var danger = false

    func makeBody(configuration c: Configuration) -> some View {
        PillBody(label: c.label, on: on, danger: danger, pressed: c.isPressed)
    }
}

/// The body of a pill button.
///
/// The pointer has to be tracked by the button's own content, because the
/// button style's configuration does not say whether the pointer is over it.
struct PillBody<L: View>: View {
    let label: L
    let on: Bool
    let danger: Bool
    let pressed: Bool
    @State private var hovering = false

    var body: some View {
        label
            .font(.system(size: TG.fontSize, weight: on ? .semibold : .medium))
            .lineLimit(1)
            .fixedSize()
            .padding(.horizontal, 12)
            .frame(height: TG.buttonHeight)
            .background(
                RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                    .fill(fill(pressed: pressed, hovered: hovering))
            )
            .foregroundStyle(labelColor(hovered: hovering))
            .contentShape(RoundedRectangle(cornerRadius: TG.radius, style: .continuous))
            .onHover { hovering = $0 }
    }

    private func labelColor(hovered: Bool) -> Color {
        if danger { return TG.danger }
        if on { return TG.onAccent }
        // A light button's label turns to the accent blue under the
        // pointer, which is Telegram's `windowActiveTextFg` behaviour.
        return hovered ? TG.accent : TG.link
    }

    private func fill(pressed: Bool, hovered: Bool) -> Color {
        if on {
            if pressed { return TG.accentRipple }
            return hovered ? TG.accentOver : TG.accent
        }
        if danger {
            if pressed { return TG.dangerRipple }
            return hovered ? TG.dangerOver : TG.bgOver
        }
        if pressed { return TG.lightRipple }
        return hovered ? TG.lightHover : TG.bgOver
    }
}

/// The header of a group of settings.
///
/// Telegram's section titles are the link blue, which is what makes them
/// read as headers rather than as more labels.
struct TGSectionTitle: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text)
            .font(.system(size: TG.fontSize, weight: .semibold))
            .foregroundStyle(TG.link)
            .padding(.top, 4)
    }
}

/// A line of explanation under a control.
struct TGNote: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text)
            .font(.system(size: TG.fontSize))
            .foregroundStyle(TG.secondary)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// The text field, in Telegram's own shape.
struct TGField: ViewModifier {
    func body(content: Content) -> some View {
        content
            .textFieldStyle(.plain)
            .font(.system(size: TG.fontSize))
            .padding(.horizontal, 10)
            .frame(height: TG.fieldHeight)
            .background(RoundedRectangle(cornerRadius: TG.radius, style: .continuous).fill(TG.bgOver))
    }
}

/// Telegram's search field.
///
/// Telegram does not use a rounded pill for searching; it uses a flat field
/// with the magnifier on the left, a cancel button on the right and a
/// one-pixel outline that turns accent blue while the field has the focus.
/// The outline is what tells the user where the keystrokes are going, so it
/// is part of the field rather than a decoration around it.
struct TGSearchField: View {
    @Binding var text: String
    var placeholder: String = "搜索"
    /// Called when the user presses Return.
    var onSubmit: (() -> Void)? = nil
    @FocusState private var focused: Bool
    @State private var hovering = false

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: "magnifyingglass")
                .font(.system(size: 12, weight: .medium))
                .foregroundStyle(focused ? TG.accent : TG.secondary)
                .frame(width: 14)
            TextField(placeholder, text: $text)
                .textFieldStyle(.plain)
                .font(.system(size: TG.fontSize))
                .foregroundStyle(TG.body)
                .focused($focused)
                .onSubmit { onSubmit?() }
            if !text.isEmpty {
                Button { text = "" } label: {
                    Image(systemName: "xmark.circle.fill")
                        .font(.system(size: 12))
                        .foregroundStyle(hovering ? TG.accent : TG.secondary)
                }
                .buttonStyle(.plain)
                .onHover { hovering = $0 }
                .help("清除")
            }
        }
        .padding(.horizontal, 9)
        .frame(height: TG.fieldHeight)
        .background(
            RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                .fill(TG.bg)
                .overlay(
                    RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                        .strokeBorder(focused ? TG.accent : TG.separator, lineWidth: 1)
                )
        )
    }
}

/// A row in a list of settings.
///
/// Telegram's settings rows are separated by a hairline, not by a card, and
/// the whole row reacts to the pointer. This draws one row with that
/// behaviour, so the settings read as one list instead of as a stack of
/// unrelated boxes.
struct TGListRow<Content: View>: View {
    var title: String
    var detail: String? = nil
    @ViewBuilder var content: () -> Content
    @State private var hovering = false

    var body: some View {
        HStack(spacing: 8) {
            VStack(alignment: .leading, spacing: 1) {
                Text(title)
                    .font(.system(size: TG.fontSize))
                    .foregroundStyle(TG.text)
                if let detail {
                    Text(detail)
                        .font(.system(size: 11))
                        .foregroundStyle(TG.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            Spacer(minLength: 8)
            content()
        }
        .padding(.horizontal, 2)
        .padding(.vertical, 4)
        .contentShape(Rectangle())
        .onHover { hovering = $0 }
        .background(
            Rectangle()
                .fill(hovering ? TG.bgOver : Color.clear)
                .opacity(hovering ? 0.6 : 0)
        )
    }
}

extension View {
    func tgField() -> some View { modifier(TGField()) }

    /// Settings controls follow Telegram: switches, accent sliders, 13pt labels.
    func tgControls() -> some View {
        self
            .font(.system(size: TG.fontSize))
            .foregroundStyle(TG.text)
            .toggleStyle(.switch)
            .tint(TG.accent)
            .controlSize(.small)
    }
}
