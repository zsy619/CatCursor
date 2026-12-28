# Telegram Desktop 设计规范（实测自源码）

> 来源：`desktop-app/lib_ui` 子模块，`ui/colors.palette`、`ui/basic.style`、
> `ui/widgets/widgets.style`。以下数值均为**从源码读出的实际值**，非估计。

## 一、颜色（`ui/colors.palette`）

| 语义键 | 值 | 用途 |
|---|---|---|
| `windowBg` | `#ffffff` | 窗口画布 |
| `windowFg` | `#000000` | 正文 |
| `windowBoldFg` | `#222222` | 粗体 / 标题 |
| `windowBgOver` | `#f1f1f1` | 悬停底色 |
| `windowBgRipple` | `#e5e5e5` | 按下底色 |
| `windowSubTextFg` | `#999999` | 次要文字 |
| `windowSubTextFgOver` | `#919191` | 次要文字悬停 |
| `windowBgActive` | `#40a7e3` | 强调蓝（填充） |
| `windowFgActive` | `#ffffff` | 强调蓝上的文字 |
| `windowActiveTextFg` | `#168acd` | 链接 / 激活文字 |
| `activeButtonBgOver` | `#39a5db` | 主按钮悬停 |
| `activeButtonBgRipple` | `#2095d0` | 主按钮按下 |
| `lightButtonBgOver` | `#e3f1fa` | 浅色按钮悬停 |
| `lightButtonBgRipple` | `#c9e4f6` | 浅色按钮按下 |
| `attentionButtonFg` | `#d14e4e` | 危险操作文字 |
| `attentionButtonBgOver` | `#fcdfde` | 危险按钮悬停 |
| `attentionButtonBgRipple` | `#f4c3c2` | 危险按钮按下 |
| `boxDividerBg` | `windowBgOver` | 分隔线 |
| `shadowFg` | `#00000018` | 阴影（8% 黑） |
| `activeLineFg` | `#37a1de` | 聚焦边框 |
| `menuSeparatorFg` | `#f1f1f1` | 菜单分隔线 |

## 二、度量（`ui/basic.style`、`ui/widgets/widgets.style`）

| 项 | 值 |
|---|---|
| 基准字号 | **13px** |
| 粗体字号 | 13px semibold |
| 盒子文字字号 | 14px |
| `roundRadiusLarge` | **6px** |
| `roundRadiusSmall` | **3px** |
| `defaultVerticalListSkip` | **6px** |
| `lineWidth` | 1px |
| 列表项高（联系人） | 58px |
| 头像 | 46px（行内 12px/6px 缩进） |
| 输入框文字边距 | `margins(0, 28, 0, 4)` |

## 三、当前应用的对照

### 颜色：全部正确，不必改

| 应用现值 | 官方键 | 结论 |
|---|---|---|
| `#40a7e3` accent | `windowBgActive` | ✅ 正确 |
| `#168acd` link | `windowActiveTextFg` | ✅ 正确 |
| `#999999` secondary | `windowSubTextFg` | ✅ 正确 |
| `#f1f1f1` bgOver | `windowBgOver` | ✅ 正确 |
| `#e3f1fa` lightHover | `lightButtonBgOver` | ✅ 正确 |
| `#d14e4e` danger | `attentionButtonFg` | ✅ 正确 |
| `#f4c3c2` danger pressed | `attentionButtonBgRipple` | ✅ 正确 |
| `#222222` text | `windowBoldFg` | ⚠️ 正文应是 `#000000` |
| `#e8e8e8` separator | — | ⚠️ 官方是 `#f1f1f1` |
| `#419fd9` selected | — | ⚠️ 无此键，应为 `windowBgActive` |
| `#e1eaef` sliderTrack | — | ⚠️ 无此键 |
| `#f4f7f9` stage | — | ⚠️ 无此键 |

### 度量：不符官方

| 项 | 官方 | 应用现值 |
|---|---|---|
| 圆角 | 6px | **8px** |
| 输入框高 | — | 30px |
| 列表项间距 | 6px | 不统一 |
| 分组标题 | 用 `windowActiveTextFg` | ✅ 已用 `TG.link` |

## 四、缺失的系统性能力（实施前 → 实施后）

| 能力 | 状态 | 实现 |
|---|---|---|
| 深色模式 | ✅ 已实现 | `Palette.Token` 同时承载浅色/深色两套值，`TG.apply(dark:)` 一次性整体换装；深色不是另一套设计，而是「同一设计 + 画布转深」 |
| 键盘导航 | ✅ 已实现 | 侧栏上下键换页（`.onKeyPress`），画廊方向键在 7 列网格中移动并显示 focus ring |
| focus ring | ✅ 已实现 | `FocusEffect`，用 `activeLineFg`（`#37a1de`）2pt 圆角描边 |
| hover 态区分 | ✅ 已实现 | 列表行悬停用 `windowBgOver`，次要文字悬停用 `windowSubTextFgOver` |
| 官方搜索框 | ✅ 已实现 | `TGSearchField`：扁平底 + 聚焦时蓝色描边 + 右侧取消按钮 |
| 危险按钮按下态 | ✅ 已实现 | `Pill(danger:)` 有 rest / hover / press 三态 |
| 侧栏图标 | ✅ 已实现 | 每页一个 SF Symbol，与 Telegram 菜单的图文并置一致 |

## 五、实施后的验证

新增 `--uicheck` 命令，把上面这些数字**钉死**，防止慢慢漂移：

```
PASS palette: 20 colours match Telegram
PASS metric: 5 measurements match Telegram
PASS contrast: 6 pairs are readable
PASS state: 4 control states are distinct
PASS appearance: the palette swaps over as a whole
```

- **palette**：20 个颜色与 `colors.palette` 逐键比对，不一致就 FAIL。
- **metric**：圆角 6、小圆角 3、字号 13、盒子字号 14、行间距 6。
- **contrast**：正文/次要文字/强调色上的文字共 6 组，低于 WCAG 阈值就 FAIL。
- **state**：每个按钮必须同时有静止/悬停/按下三态，且三态颜色互不相同。
- **appearance**：深浅两套必须同时改变画布**和**文字**和**次要文字**，否则 FAIL——这正是「深色只是换皮」这条规则的可测形式。

还有一个 `--uicolors`，它查的是另一类问题：

```
PASS colour literals: the interface takes every colour from the palette
```

界面里有些地方是手画的：沙盒舞台、模拟窗口顶栏、缩略图边框。这些地方如果直接写死一个颜色，深色模式下一块白色标题栏就会留在深色界面中间——这正是实际发生过的缺陷。

`--uicolors` 读源码，把所有硬编码的颜色字面量找出来，只允许「有语义的颜色」（骨骼的三色、毛线球的棕黄、模拟窗口的交通灯）出现，其余一律 FAIL。

这两项检查已并入 `./regress.sh`，与 13 项既有检查并列，全绿才算通过。

## 六、快照工具

```
CATCURSOR_APPEARANCE=light ./build/CatCursor.app/Contents/MacOS/CatCursor --snapstudio /tmp/ui_light.png
CATCURSOR_APPEARANCE=dark  ./build/CatCursor.app/Contents/MacOS/CatCursor --snapstudio /tmp/ui_dark.png
```

`CATCURSOR_APPEARANCE` 只影响本次运行，不会写回用户设置。
