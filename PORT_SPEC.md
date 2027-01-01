# CatCursor 工程说明

当前产品是 Rust 树：`Cargo.toml` 与 `src/`。移植前的 Swift 原稿已经删除。`PORT_SPEC.md` 保留移植期间的命名约定。

当前分支 `rust`。

## 工具链与命令
- cargo 在 `$HOME/.cargo/bin`，命令前先 `source "$HOME/.cargo/env"`。
- 编译检查：`cargo check 2>&1 | grep -E "^error|src/<你的文件>"`。其它未完成的模块可能有报错，**只关心你自己负责的文件**；不要修改别人负责的文件、`Cargo.toml`、`src/math.rs`、`src/style.rs`、`src/species.rs`、`src/catalog.rs`、`src/species_data.rs`、`src/builtins.rs`、`src/main.rs`。
- objc2 0.6 / objc2-* 0.3 的 API 可在 `~/.cargo/registry/src/*/objc2-*/src/` 查阅（例如 `grep -rn "fn setFrameOrigin" ~/.cargo/registry/src/*/objc2-app-kit-0.3*/`）。

## 命名约定（重要）
- crate 已在 `main.rs` 开启 `#![allow(non_snake_case, ...)]`，因此**结构体字段、函数、方法、枚举变体一律保持 Swift 原名**（如 `headYaw`, `buildRig`, `Act::LieDown`），方便逐行对照。
- Swift 存储属性 → Rust `pub` 字段（字段名同 Swift）。
- Swift 计算属性 → Rust 方法（方法名同 Swift，如 `fn cycleDuration(&self) -> f32`）。
- Swift 全局自由函数 → Rust `pub fn`。
- Swift 带默认参数的方法 → Rust 用不同名辅助函数或显式全参（在跨模块接口里明确写出）。
- Swift 枚举：`enum Act: String` 变体名首字母大写（`LieDown`），`rawValue()` 方法返回 Swift rawValue 字符串。

## 已完成的共享模块
- `crate::math`：`V2(x,y)`/`V3(x,y,z)`/`V4(x,y,z,w)`（类型与同名构造函数都可，字段 `.x .y .z .w`，实现 + - * / 与标量乘除）、`V3::splat(v)`、`simd_mix(a,b,t)`（t 可为 V3 或 f32）、`simd_mix2`、`simd_normalize`、`simd_dot`、`simd_cross`、`simd_length`、`mix/clamp01/smooth/frac/wrap_angle`、自由函数 `sin cos tan abs sqrt floor round hypot atan2 powf min max clampf`。
  - 注意 `simd_mix(a, b, V3(repeating: t))` → `simd_mix(a, b, t)` 或 `simd_mix(a, b, V3::splat(t))`。
- `crate::style`：`Animal`（82 个变体，`Animal::ALL`，`raw_value()`, `code()`, `label()`, `word()`, `is_bespoke()`, `is_bird()`, `is_fish()`, `is_cat` 等，`profile() -> SpeciesProfile`, `profile_pattern()`, `profile_pattern_needs_nose()`, `default_tail()`, `default_crest()`, `group()`）；`Pattern`(0..11, `ALL`, `raw_value()->i32`), `TailKind`, `Crest`, `Accessory`；`Style` 字段为 snake_case 公开字段：`id, name, animal, pattern, fur, fur2, eye, pupil, pupil_size, eye_size, outline, outline_width, inner, nose, accent, accessory, accessory_color, chub, head, ears, tail, fluff, word, emoji, image_file, tail_kind, crest, group_override`；方法 `resolved_tail()`, `resolved_crest()`, `is_builtin()`, `group()`, `display_name()`, `short_name()`, `visual_signature()`；`builtins() -> &'static Vec<Style>`，`builtin_by_id(id) -> Option<&'static Style>`，`Style::random()`，`rand_in(lo, hi)`，`new_uuid()`。
- `crate::species`：`Aspect`(Quadruped,Bird,Fish,Serpent,Arachnid,Insect,Cetacean,Cephalopod,Jelly), `HeadShape`, `EarShape`, `MuzzleShape`, `LegStyle`, `Gait`, `Extra`, `AnimalGroup`（`ALL`, `raw_value()`, `label()`, `order()`）, `SpeciesProfile`（**Copy**，字段：`aspect, head, ears, muzzle, legs, gait, extras: [bool;31], neck, leg_len, body_len, girth, head_size, tail, tail_len, pattern, group`；方法 `has_extra(Extra)->bool`、`has(Extra)->bool`、`head_radius_base()`、`neck_gap()`）；`extras_set(&[Extra])->[bool;31]`。
- `crate::species_data::profile(name: &str) -> Option<SpeciesProfile>`。
- `crate::catalog`：`NAMES`, `zh(id)`, `en(id)`, `group(id)`, `word(id)`。

## 数值细节
- Swift `Float` → Rust `f32`，`Double` → `f64`，`CGFloat` → `f64`（CG 坐标。
- Swift `sin(x)` 等浮点函数直接用 `math::sin` 等（`use crate::math::*;` 引入）。`Float.pi` → `std::f32::consts::PI`，`.pi` 字面量用 `3.141592653589793_f32` 或常量。
- 随机数：`crate::style::rand_in(lo, hi)`、`rand_bool()`、`rand_f32()`。
- 省略参数用结构体默认值（`..Default::default()`）。

## 线程/ObjC 注意
- objc2 0.6 需要在 `unsafe` 里调用 ObjC 方法；MainThreadMarker 获取主线程 `unsafe { MainThreadMarker::new_unchecked() }`（在主线程上）。
- 不要使用 `unwrap()` 在可能为空的地方造成崩溃（与 Swift 可选语义一致）。

## 跨模块契约（后续模块必须遵守）

### Pose / Rig（由其他代理编写）
- `crate::pose`：`Act`（21 变体，`ALL`, `featured`, `quickBar`, `rawValue()`, `from_raw_value()`, `label()`, `shortLabel()`, `duration()`, `cycleDuration()`）、`EyeMode`（`Open/Happy/Closed/Dizzy`, `rawValue()->f32`）、`Pose`（camelCase 字段 + `Default`/`speed()`/`calm()`/`still()`/`spring`）、`Animator`（pub 字段 `act, t, time, pose, turnRate, push, heading, phase, cycles, gait, held, rollAngle, rollSpeed, loudness, speed, isFish, isShark, isDolphin, isSeal, isTurtle, isBird, birdIsPenguin, birdIsOwl, birdIsGoose, isCrab, isFrog, isSquirrel, isGiraffe, isCatalog, catalogGait, catalogAspect, catalogProfile`；`Default`/`new()`；`play(a, restart)`、`snap()`、`goalPose()`、`seek(x)`、`step(dt)`、`eyes()`、`spin()`、`finished()`）、`legStep`、`wrapAngle`。
- `crate::rig`：`canvasW=240.0`, `canvasH=220.0`, `originU: V2`, `projectGround(x,y)`, `Part`（28 变体，`rawValue()->f32`, `from_raw_value`）、`Prim`（#[repr(C)]，字段 `a,b,sh,up,info,bb: V4`，每行一个）、`Uniforms`（#[repr(C)]，19 个 `V4` 字段每行一个：view, headC, headF, headL, headU, fur, fur2, eye, pupil, outline, line, inner, acc, p1, p2, p3, p4, bbox, viewport）、`RigFrame { prims: Vec<Prim>, groundHeights: Vec<f32>, worldPts: Vec<(V3,V3,f32,Part)>, u: Uniforms, head: V2, earTop: V2, paw: V2, bones: Vec<Vec<V2>>, wantBones: bool, collectMetrics: bool }`、`buildRig(poseIn: &Pose, s: &Style, heading: f32, eyes: EyeMode, spinner: f32, time: f32, shadow: f32, bones: bool, speed: f32, gait: f32, phase: f32, metrics: bool) -> RigFrame`、`hex_rgba(&str) -> V4`。

### Renderer / Effects / Still / CatView（`src/renderer.rs`, `effects.rs`, `still.rs`, `cat_view.rs`）
- `Renderer::shared() -> &'static Renderer`；`isAvailable(&self) -> bool`；`device(&self) -> Option<&objc2_metal::MTLDevice>`；`draw(&self, f: &RigFrame, layer: &objc2_quartz_core::CAMetalLayer)`；`image(&self, f: &RigFrame, crop: CGRect, scale: f64) -> Option<CGImage>`（objc2_core_graphics::CGImage）。
- `effects::active(a: &Animator) -> bool`；`effects::draw(c: &CGContext, a: &Animator, f: &RigFrame, s: &Style, bones: bool)`。
- `still`：`pub enum Still {}` 命名空间函数（或模块函数）：
  - `Still::image(s: &Style, act: Act, t: f32, heading: f32, scale: f64, crop: CGRect, shadow: f32, bones: bool) -> Option<CGImage>`（另有 `image_tweak(..., tweak: &dyn Fn(&mut Pose))`）
  - 常用默认：`Still::image_default(s)` 用 act=.Idle, t=0, heading=-2.3, scale=2.0, crop=全画布(0,0,240,220), shadow=1.0, bones=false；以及 `Still::crop_full() -> CGRect`
  - `Still::frames(s, act, heading, count, scale, bones) -> Vec<CGImage>`
  - `Still::spriteSheet(s, act, heading, count, cols, cellW, cellH, bones) -> Option<CGImage>`
  - `Still::writeSpriteSheet(s, act, heading, bones, url: &std::path::Path) -> bool`
  - `Still::head(s, px: f64) -> Option<CGImage>`、`Still::appIcon(s, px: usize) -> Option<CGImage>`、`Still::png(img: CGImage, path: &str)`
  - `Still::sheet(path)`, `Still::chars(path)`, `Still::thumb(name, path)`, `Still::views(name, path)`, `Still::char(name, path)`
  - `Sticker::image(s: &Style) -> Option<CGImage>`（或 `still::sticker_image`）
  - `Store::folder() -> std::path::PathBuf`（环境变量 `CATCURSOR_DIR` 优先；否则 `~/Library/Application Support/Cat Cursor`，排除备份）
- `CatView`（`cat_view`）：`CatView::new(frame: CGRect) -> CatView`；`pub fn view(&self) -> Retained<NSView>`（可直接赋值 window.contentView）；`pub fn render(&self, a: &Animator, s: &Style, bones: bool)`；`pub fn setFrame(&self, frame: CGRect)`（或通过 view 的 setFrame）。

### Model（`src/model.rs`）
- `pub type ModelRef = std::rc::Rc<std::cell::RefCell<Model>>;`
- `pub enum Appearance { Light, Dark, System }`（`rawValue()`/`label()`/`from_raw_value`）
- `pub struct Model` 公开字段（读）：`custom: Vec<Style>`, `selected: String`, `current: Style`, `enabled: bool`, `size: f64`, `opacity: f64`, `hidePointer: bool`, `showDot: bool`, `hideTyping: bool`, `naps: bool`, `sounds: bool`, `soundVolume: f64`, `showBones: bool`, `windowPerching: bool`, `pointerSize: f32`, `pointerEditing: bool`, `followSystemPointer: bool`, `systemPointerSize: f32`, `pointerFill: String`, `pointerOutline: String`, `customizePointer: bool`, `pointerSpeed: f64`, `customizePointerSpeed: bool`, `loginError: Option<String>`, `appearance: Appearance`, `forcedAppearance: Option<Appearance>`.
- 方法：`new() -> Model`（环境变量 `CATCURSOR_DIR` → 测试用 UserDefaults suite `local.catcursor.test`）、`all(&self) -> Vec<Style>`、`edit(&mut self, f: impl FnOnce(&mut Style))`、`add(&mut self, s: Style)`、`duplicate(&mut self)`、`remove(&mut self, s: &Style)`、`choosePicture(&mut self)`、`exportCharacters(&mut self)`、`importCharacters(&mut self)`、`resetToDefaults(&mut self)`、`commitPointerSize(&mut self)`、`applyPointerColors(&mut self)`、`applyAppearance(&mut self)`、`isDarkAppearance(&self) -> bool`、`atLogin(&self) -> bool`、`setAtLogin(&mut self, on: bool)`、`sound(&self, a: Act)`、`save(&mut self)`、`scheduleSave()`、`set_selected(&mut self, s: String)`、`set_enabled(&mut self, v: bool)`、`set_size(&mut self, v: f64)`、`set_opacity(&mut self, v: f64)`、`set_soundVolume(&mut self, v: f64)`、`set_sounds(&mut self, v: bool)`、`set_showBones(&mut self, v: bool)`、`set_windowPerching(&mut self, v: bool)`、`set_hidePointer(&mut self, v: bool)`、`set_showDot(&mut self, v: bool)`、`set_hideTyping(&mut self, v: bool)`、`set_naps(&mut self, v: bool)`、`set_pointerSize(&mut self, v: f32)`、`set_followSystemPointer(&mut self, v: bool)`、`set_pointerFill(&mut self, v: String)`、`set_pointerOutline(&mut self, v: String)`、`set_customizePointer(&mut self, v: bool)`、`set_pointerSpeed(&mut self, v: f64)`、`set_customizePointerSpeed(&mut self, v: bool)`、`set_appearance(&mut self, v: Appearance)`。
- 设置变更后不依赖 UIKit/SwiftUI 发布；由 UI/App 根据调用同步（如 set_enabled 后由 App 启动/停止 Overlay）。

### SystemPointer*（三个模块）
- `system_pointer_size`: `pub struct SystemPointerSize;` 关联常量/函数：`standard`, `minimum`, `maximum`, `steps(&self)->&'static [(String,f32)]`, `clamp(v)`, `current()`, `size()`, `liveScale()`, `preview(v)`, `apply(v)`, `reload()`, `arrowPoints()`.
- `system_pointer_color`: `Color { red, green, blue, alpha: f64 }`（`black`, `white`, `hex(&self)->String`, `from_hex`）；`SystemPointerColor::{fill(), outline(), isCustomized(), apply(fill, outline), restoreSystemColors(), rememberCurrentColors()}`。
- `system_pointer_speed`: `SystemPointerSpeed::{minimum, maximum, clamp(v), current(), apply(v)->bool, restore(v)->bool}`。

### Sounds / Safety / Follower / Overlay
- `sounds`: `Sounds::shared()`, `Sounds::preload(voice: Option<Animal>)`, `play(act, animal, volume)`, `broken() -> Vec<String>`, `Sounds::name(act, animal) -> Option<String>`, `Sounds::names() -> Vec<String>`.
- `safety`: `Safety::{guarded, installGlobalHandler, skippedFrames(), lastError()}`（`guarded<T>(f: impl FnOnce() -> T) -> Option<T>`）。
- `follower`: `WindowLedge { minX, maxX, y: f64 }`, `MouseSample { p: CGPoint, left, right, other: bool, leftClicks, rightClicks, otherClicks: i32, scroll: f64, volume: Option<f32>, busy, small: bool, perchLedge: Option<WindowLedge> }`, `Follower { pub anim: Animator, pub pos: CGPoint, pub size: f64, pub allowSleep: bool, shrink, idle, gap, perched, cue (读) }`，`Follower::new()`, `step(&mut self, dt: f64, m: &MouseSample)`, `jump(&mut self, p: CGPoint)`.
- `overlay`：`Overlay` 为可克隆句柄（内部 `Rc<RefCell<OverlayInner>>`），提供：
  - `Overlay::new(model: ModelRef) -> Overlay`
  - `start(&self)`、`stop(&self)`、`isRunning(&self) -> bool`、`windowNumber(&self) -> isize`
  - `withInner<R>(&self, f: impl FnOnce(&mut OverlayInner) -> R) -> R`（`OverlayInner` 公开字段 `pub follower: Follower`, `pub yarn: Yarn`, `pub script: Option<Box<dyn FnMut(f64) -> Option<MouseSample>>>`）
  - `yarnPresent(&self) -> bool`、`yarnToss(&self, from: CGPoint)`、`yarnRemove(&self)`
  - `Yarn` 提供 `present()`, `toss(from: CGPoint)`, `remove()`, `grab()`, `step(dt, pointer, held, catDrag)`, `moving()`（Yarn 可内含 ObjC 窗口；Yarn 本身也做成可 Clone 句柄或置于 OverlayInner 中，按实现方便）
  - `SystemPointer::{visible(), hide(), show(), recoverIfLeftHidden(), restoreOnCrash()}`
  - `OverlayLevel::{cursor(), dot(), pet(), yarn()}`, `WindowPerchScanner::{scan(includeLedges, dotWindow), nearestLedge(ptr, ledges, threshold), desktopTop()}`, `overlayWindow(size, level) -> Retained<NSPanel>`
  - `SystemVolume::read() -> Option<f32>`
  - Overlay 内部如需 Model 修改（pointerSize/systemPointerSize），通过 `model.borrow_mut()` 短借。

### Palette / Theme
- `palette`: `Palette::HSV`, `Palette::Token`（light/dark 全字段）, `Palette::Semantic` 常量, `Palette::light()/dark()/colorize/colorized/hexString`。
- `theme`: `TG`：颜色字段与 `TG::apply(dark: bool)`、`TG::isDark()`、`TG::token()`、`TG::nsBg()`、`TG::nsStage()`；AppKit 控件辅助（Pill 等可选）。

### Checks / CLI（`src/checks.rs`）
- `checks::layoutcheck::run() -> bool`
- `checks::framingcheck::run() -> bool`，`checks::framingcheck::crop(s: &Style) -> CGRect`
- `checks::anatomy::check() -> bool`
- `checks::undulate::check() -> bool`，`multileg`, `stance`, `hooves`, `features`, `air` 同签
- `checks::uicheck::run() -> bool`，`uicolors::run() -> bool`，`pointercolor::run() -> bool`，`pointerspeed::run() -> bool`，`pointersize::run() -> bool`，`cursorimage::run() -> bool`
- `checks::animmeasure::run(arg: &str)`；`checks::renderbench::{run(frames: usize)->bool, live(frames: usize)->bool}`；`checks::selftest::{logic()->bool, run(...) }`。

### Studio（`src/studio.rs`）
- `pub fn open_control_center(model: ModelRef, overlay: Rc<RefCell<Overlay>>) -> ...` 打开的窗口控制器；保留 4 个标签页全部功能；窗口标题「喵趣光标 · CatCursor 控制中心」，大小 1100x760，最小 980x700，`setFrameAutosaveName("CatCursorStudio")`。
