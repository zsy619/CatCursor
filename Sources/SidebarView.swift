import SwiftUI

/// The source list on the left of the control centre.
///
/// This used to be an inline computed property on `ControlCenterView`, which
/// meant every change to the model rebuilt the whole sidebar along with the
/// page. It is a separate view with its own inputs now, and it watches the
/// palette bus itself so the colours can move without the parent redrawing
/// everything.
struct SidebarView: View {
    @ObservedObject var model: Model
    @ObservedObject var state: ControlCenterState
    /// The palette bus. The colours are plain values, so this is what tells
    /// the view that it has to draw itself again after the palette moved.
    @ObservedObject private var bus = TG.bus
    @FocusState.Binding var focus: Int?

    /// The pages of the control centre.
    ///
    /// Each one has an icon, because a source list without icons is harder
    /// to scan than one with them, and Telegram's own menus use an icon
    /// beside every entry.
    private let pages: [(String, String, String)] = [
        ("游乐场", "Playground", "cat"),
        ("捏脸工坊", "Make Your Own", "wand.and.stars"),
        ("骨骼与机制", "Mechanism", "point.3.connected.trianglepath.dotted"),
        ("帧动画表", "Sprite Sheet", "square.grid.2x2"),
    ]
    private let pageCount = 4
    @State private var hoverPage: Int?

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 10) {
                Image(nsImage: Thumbs.image(model.current)).resizable()
                    .frame(width: 36, height: 36)
                    .clipShape(RoundedRectangle(cornerRadius: TG.radiusSmall, style: .continuous))
                VStack(alignment: .leading, spacing: 1) {
                    Text("喵趣光标").font(.system(size: 14, weight: .semibold)).foregroundStyle(TG.text)
                    Text(model.current.displayName).font(.system(size: 11)).foregroundStyle(TG.secondary).lineLimit(1)
                }
            }
            .padding(.horizontal, 12)
            .padding(.top, 12)
            .padding(.bottom, 10)

            // A hairline, the way Telegram separates the header of a list
            // from the list itself.
            Rectangle().fill(TG.separator).frame(height: 1)
                .padding(.horizontal, 12)

            VStack(spacing: 2) {
                ForEach(pages.indices, id: \.self) { i in
                    Button { state.tab = i } label: {
                        HStack(spacing: 10) {
                            Image(systemName: pages[i].2)
                                .font(.system(size: 13))
                                .frame(width: 18)
                                .foregroundStyle(state.tab == i ? TG.onAccent : TG.secondary)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(pages[i].0).font(.system(size: 13, weight: state.tab == i ? .semibold : .regular))
                                Text(pages[i].1).font(.system(size: 11))
                                    .foregroundStyle(state.tab == i ? TG.onAccent.opacity(0.8) : TG.secondary)
                            }
                            .foregroundStyle(state.tab == i ? TG.onAccent : TG.text)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 10)
                        .frame(height: 44)
                        .background(
                            RoundedRectangle(cornerRadius: TG.radius, style: .continuous)
                                .fill(state.tab == i ? TG.accent : (hoverPage == i ? TG.bgOver : Color.clear))
                        )
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .onHover { hoverPage = $0 ? i : (hoverPage == i ? nil : hoverPage) }
                    .focusEffect($focus, equals: i)
                    .focused($focus, equals: i)
                    .onTapGesture { focus = i }
                    // The keyboard walks the list, and the page follows the
                    // focus, the way Telegram's own menus behave.
                    .onKeyPress(.upArrow) {
                        let next = max(0, i - 1); focus = next; state.tab = next; return .handled
                    }
                    .onKeyPress(.downArrow) {
                        let next = min(pageCount - 1, i + 1); focus = next; state.tab = next; return .handled
                    }
                }
            }
            .padding(.horizontal, 8)
            .padding(.top, 8)

            Spacer(minLength: 0)

            // The appearance lives at the foot of the list, because it is
            // the one setting that applies to the whole application rather
            // than to the pet.
            VStack(spacing: 4) {
                HStack(spacing: 8) {
                    Image(systemName: "circle.lefthalf.filled")
                        .font(.system(size: 12)).frame(width: 18).foregroundStyle(TG.secondary)
                    Text("外观").font(.system(size: 12)).foregroundStyle(TG.secondary)
                    Spacer(minLength: 0)
                    Picker("", selection: $model.appearance) {
                        ForEach(Model.Appearance.allCases, id: \.self) { Text($0.label).tag($0) }
                    }
                    .labelsHidden()
                    .controlSize(.mini)
                    .tint(TG.accent)
                }
                .padding(.horizontal, 10)
            }
            .padding(.horizontal, 8)
            .padding(.bottom, 10)
        }
        .frame(width: 196)
        .background(TG.bg)
    }
}
