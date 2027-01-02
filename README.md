# 喵趣光标 · CatCursor (macOS 原生桌面应用)

基于开源项目 [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor) 的 Metal + AppKit 程序化骨骼与弹簧物理引擎底座，深度融合桌面交互体验打造的 **macOS 原生 Rust 桌面光标宠物与动作工坊应用**。界面与系统能力走 AppKit / Metal，Rust 侧通过 objc2 调用这些系统框架。

## 界面预览

桌面上的午夜黑猫与行走中的大熊猫：

<p>
  <img src="docs/screenshots/pet-midnight.png" alt="桌面上的午夜黑猫" width="180">
  <img src="docs/screenshots/pet-panda.png" alt="桌面上行走的大熊猫" width="180">
</p>

控制中心采用 Telegram Desktop 的浅色与深色外观，左侧分页栏切换游乐场、捏脸工坊、骨骼与机制、帧动画表。

### 游乐场

![游乐场：微缩桌面沙盒、动作快捷栏与实时桌面控制](docs/screenshots/playground.png)

### 深色外观

![深色外观下的游乐场](docs/screenshots/playground-dark.png)

### 捏脸工坊

![捏脸工坊：实时预览、外观编辑与角色画廊](docs/screenshots/workshop.png)

### 光标行为

![光标行为：系统指针大小、隐藏箭头与桌面宠物开关](docs/screenshots/cursor-settings.png)

### 骨骼与机制

![骨骼与机制：24 帧预览、动作选择与朝向方向盘](docs/screenshots/mechanism.png)

### 帧动画表

![帧动画表：6×4 共 24 帧，可导出透明 PNG](docs/screenshots/sprite-sheet.png)

### 角色

午夜黑猫的四视图，以及内置角色的前几行：

![午夜黑猫四视图](docs/screenshots/midnight-views.png)

![内置角色四视图节选](docs/screenshots/characters.png)

## 核心特性

1. **105 个内置角色 + 无限 DIY 捏脸**
   - 内置午夜黑猫（Midnight）、橘子虎斑（Marmalade）、燕尾绅士（Tuxedo）、三花团子（Calico）、暹罗奶茶（Siamese）、烟灰胖喵（Smoke）、绒尾赤狐（Fox）、垂耳雪兔（Bunny）、蜂蜜棕熊（Bear）、奶斑小狗（Puppy）、圣诞黑喵（Santa Paws）、萌蛙表情（Emoji）、大熊猫（Panda）、小熊猫（Red Panda）、霸王龙（T-Rex）、三角龙（Triceratops）、剑龙（Stegosaurus）、糖果粉恐龙（Pink Dino）、金鱼（Goldfish）、蓝吊鱼（Blue Tang）、公鸡（Rooster）、鹅（Goose）、大白鲨（Great White Shark）、小海豹（Harbor Seal）、水豚卡皮巴拉（Capybara）、柯基犬（Corgi）、帝企鹅（Emperor Penguin）、小海豚（Bottlenose Dolphin）、小海龟（Sea Turtle）、猫头鹰（Owl）、花蟹（Flower Crab）、绿皮蛙（Tree Frog）、小松鼠（Squirrel）、小粉猪（Pink Pig）、小刺猬（Hedgehog）与长颈鹿（Giraffe）。上游原来的 12 个角色都在这份名单里。
   - **超级英雄 · Heroes**：伏特爪（Voltpaw，闪电）、余烬狐（Emberfox，火焰）、霜兔（Frostbun，冰霜）、磐石熊（Bouldor，震地）、暮爪（Duskclaw，暗影）、新星犬（Novahound，星光）。它们穿战衣或头罩、披披风，奔跑、拍爪和叫唤时会放出对应能力。
   - **游鱼 · Fish** 拥有专属的身体结构：水平纺锤形鱼身、背鳍帆、胸鳍与腹鳍、以及随游动起伏的扇形尾鳍；动作改为「游泳波」而非四足行走，并配有专属的「BLUB!」气泡音效。
   - **家禽 · Poultry** 同样拥有独立身体结构：公鸡带锯齿鸡冠、肉垂、尖锐弯钩喙与两片高翘镰刀尾羽；鹅则为修长的 S 形长颈与短钝喙。两者的动作改为「踱步摇摆」，并配有专属的「COCK-A-DOODLE!」鸡鸣与「HONK!」鹅叫音效。
   - **新伙伴 · New Friends** 六个物种各有专属身体结构与动作逻辑：
     - **花蟹**：扁宽蟹壳、八条向两侧扇形张开的关节腿、两只三段式大螯与两根眼柄；侧向横移的「波浪侧行」步态。
     - **绿皮蛙**：宽扁楔形头部、鼓起的顶眼与宽嘴线；巨大的折叠后腿，以「蹲踞—弹射—滑翔」的跳跃步态前进，舌头会弹出。
     - **小松鼠**：直立蹲坐的躯干、胸前抱爪、竖起的圆耳；一条从基部到尖端都保持粗壮的巨大蓬尾，在背后拱成半圆。
     - **小粉猪**：圆钝的猪鼻盘（含两个鼻孔）、垂下的三角耳与三节卷曲的螺旋尾。
     - **小刺猬**：尖细的吻部、低伏的身形与覆满背部的尖刺（复用恐龙背刺机制，但更密更矮）。
     - **长颈鹿**：四节极长的 S 形颈链、超长细腿与蹄、头顶的骨角，以及专属的「长颈鹿斑纹」花纹。
   - **物种目录 · Species Catalogue（新增 50 个）**：新增 50 个物种，并引入**声明式物种描述层**——每个物种由一份 `SpeciesProfile` 数据描述（形态族、头型、耳型、吻型、足型、步态、颈长/腿长/体长/体围/头身比例、尾型、花纹、分组），Rig 与 Animator 只读取这份数据，不再为每个物种写分支代码。新增物种从此只需在 `src/species_data.rs` 增加一行。
     - **形态族（Aspect）**：四足、鸟类、鱼类、蛇形、蛛形、昆虫、鲸豚、头足、水母九种，每族有自己的腿/翅/鳍/触手构造。
     - **步态（Gait）**：行走、小跑、摇摆、蜿蜒、横移、振翅、脉动、游动、跳跃九种，每种有专属的身体运动曲线。
     - 覆盖农场家畜（奶牛、绵羊、白马、山羊、牧羊犬、毛驴、羊驼、骆驼）、野生动物（小鹿、大象、河马、犀牛、狮子、老虎、豹子、灰狼、浣熊、袋鼠、考拉、树懒）、爬行小兽（鳄鱼、蜥蜴、小蛇、犰狳）、袖珍萌物（小老鼠、仓鼠、跳鼠、鼹鼠、野兔）、鸟类（鸭子、天鹅、孔雀、鹦鹉、火烈鸟、乌鸦、雄鹰、巨嘴鸟、鸵鸟、几维鸟、家燕）、海洋（锦鲤、食人鱼、海马、鮟鱇鱼）与无脊椎奇客（章鱼、水母、蜘蛛、蝎子、蝴蝶、蚂蚁、龙虾）。
     - 每个物种配有专属合成音效（56 个新增 WAV，如奶牛 MOO!、狮子 ROAR!、鲸鱼 SONG!、蜘蛛 TICK!）。
   - **家燕 · Swallow（新增）**：深蓝黑色的背羽、浅色的腹羽、锈红色的喉部与眉斑，是识别家燕的三个关键特征。
     - 新增两个骨架特征：**叉尾（forkedTail）**——两条张开的长尾羽，中间留出缺口，这是家燕科最显眼的轮廓；**尖翼（pointedWings）**——翅膀画成一片后掠的尖刃，而不是其他鸟类的圆弧翼。
     - 两者都由声明式物种描述层驱动（`SpeciesProfile.extras`），所以以后任何需要这两种轮廓的鸟都只需加一行数据。
     - 专属「CHEEP!」音效：一串高亢短促的颤鸣，末尾一声略长的收尾。
   - **十二生肖 · Chinese Zodiac（新增）**：新增「十二生肖」分组，包含子鼠（Rat）、丑牛（Ox）、寅虎（Tiger）、卯兔（Rabbit）、辰龙（Dragon）、巳蛇（Snake）、午马（Horse）、未羊（Goat）、申猴（Monkey）、酉鸡（Rooster）、戌狗（Dog）、亥猪（Pig）共 12 个角色。其中辰龙与申猴为全新声明式物种（`dragon` 带龙角、鬃毛、龙须与背脊、鱼鳞花纹；`monkey` 圆耳、长尾、短吻），其余 10 个复用现有物种并配以各自的生肖配色与专属语音（新增 `voice-dragon.wav`、`voice-monkey.wav`）。
   - **角色画廊重做**：角色从 36 个增至 87 个后，原来的单条横向滚动条已无法检索。画廊改为**可搜索 + 分组标签 + 自适应网格**：顶部即时搜索（按中文名/英文名/物种名匹配），下方分组标签（每个标签带数量），主体为 7 列自适应网格，滚动即可纵览全量角色。
   - 界面标签同时提供中文与英文（如「待机 · Idle」），支持毛色/花纹/耳型/尾型/眼型/配饰/体型滑块与自定义贴纸图片，修改即实时应用到桌面宠物。
2. **21 种程序化弹簧动作状态**
   - 覆盖待机（Idle）、散步（Walk）、奔跑（Run）、坐姿（Sit）、等待（Loading）、趴卧（Lie down）、睡觉（Sleep + 飘动 Zzz）、醒来（Wake up）、左爪/右爪/双爪（Left/Right/Both paws）、旋转摔倒（Spin & fall + 星星）、呼噜转圈（Purr & turn + 爱心）、伸懒腰（Stretch）、叫声气泡（Voice）、翻滚（Roll）、滚轮拉长（Scroll stretch）、刨地嗅探（Dig/sniff + 尘土）、轻摇（Shake gently）与剧烈摇晕（Shake hard + 晕眩水洼与蚊香眼）。
3. **骨骼视图（Show Bones）与窗口顶栏攀爬（Window Perching）**
   - 实时绘制红（脊柱）、蓝（四肢关节）、黄（末梢）关节点与虚线骨链，同时支持桌面悬浮层和控制中心预览。
   - 利用 `CGWindowListCopyWindowInfo` 优雅检测屏幕可见窗口顶栏，鼠标悬停窗口顶部时宠物会跳上顶栏巡逻或趴卧（无需强制辅助功能权限，取不到时自动静默降级）。
4. **原生控制中心（左侧分页栏）**
   - 界面跟随 Telegram Desktop 的浅色与深色设计系统，可在侧栏底部切换浅色、深色或跟随系统。
   - **游乐场（Playground）**：可交互微缩桌面沙盒（拖拽毛线球 + 测试窗口顶栏攀爬）、12 格动作快捷触发与实时桌面控制。
   - **捏脸工坊（Make Your Own）**：完整 DIY 外观编辑器与光标行为设置；物种切换改为由 profile 驱动的通用规则（花纹与鼻子自动匹配），不再维护硬编码分支。
   - **M6 界面增量**：捏脸工坊底部新增物种特征标签（由 profile 自动生成）与可滚动的「内核基因组」滑块（每物种 12 项声明式形态参数，随角色保存在 styles.json，旧文件/新字段兼容）；「更多动作」展开全部 21 个动作，并新增 4 个由内核反应定义生成的点击/滚轮/玩具/窗沿反应预览按钮。
   - **骨骼与机制（Mechanism）**：居中 Metal 预览台、21 动作选择器、3×3 朝向方向盘、24 帧进度条、单帧步进与 0.25x/0.5x/1x 倍速播放。
   - **帧动画表（Sprite Sheet）**：实时 24 帧（6×4）网格预览，点击任意帧跳转单帧检查，支持通过 `NSSavePanel` 一键导出透明 PNG 精灵图。
5. **可配置的原始鼠标指针大小（新增）**
   - 控制中心新增「原始鼠标指针」区块，可直接调节 macOS 系统指针的大小（标准 / 大 / 特大 / 超大四档 + 无级滑块），点击圆点的大小会同步跟随指针比例。
   - 指针大小保存在 macOS 的辅助功能显示器偏好中（`com.apple.universalaccess` → `mouseDriverCursorSize`），因此与「系统设置 › 辅助功能 › 显示器」完全一致，两边同步生效。
   - 「跟随系统指针大小」开关打开后，应用只读取系统值而不写入，所以在系统设置里改大小同样会实时反映到宠物身上。
6. **可配置的指针颜色与指针移动速度（新增）**
   - **指针颜色**：控制中心新增「指针颜色」区块，可分别设定指针的**内部颜色**（箭头本身的颜色）与**边框颜色**（描边），关闭开关即恢复系统默认的黑箭头白边。
   - 这不是自制的一套设置，而是 macOS 辅助功能里的同一项：指针颜色由 `com.apple.universalaccess` 里的 `cursorFill` / `cursorOutline` / `cursorIsCustomized` 三项决定，应用写的正是系统自己读的那三个值，因此与「系统设置 › 辅助功能 › 显示器 › 指针」双向同步。
   - 应用**从系统读回**指针颜色并显示，而不是只显示自己保存的值：用户在系统设置里改了颜色，控制中心会显示改后的颜色。
   - **指针移动速度**：新增「跟踪速度」滑块，范围 0 到 10，与「系统设置 › 鼠标 › 跟踪速度」是同一个值（`com.apple.mouse.scaling`）。
   - 两个开关（自定义颜色、自定义速度）默认关闭，关闭时应用只读取系统当前值，绝不改写用户的系统设置。
7. **脚下不滑的动画物理（新增）**
   - 以前所有角色的脚在身体移动时都会「打滑」——脚在身体坐标系里做独立摆动，世界坐标里却在滑行，看起来像月球步。根因是脚的运动没有跟身体速度挂钩。
   - 现在全项目共用一条硬约束：**踩在地上的脚在世界坐标里必须静止**。实现方式是把脚在身体坐标系里的后退量设为「身体在这段着地时间内走过的距离」，因此无论速度多快，脚都精确钉在落点。
   - 步频由「自然步幅」推导：速度快时增加**步数**而不是拉长步幅，超出腿长上限的部分由**缩短着地时间**吸收——这正是真实动物从走变成小跑、再变成疾驰的物理原因。
   - 身体的腾空高度由脚推导（有脚着地时身体落地，脚离地时身体沿弧线抬起），因此着地瞬间身体高度恰好为 0，不会出现「脚落地时身体还在空中」的漂浮感。
   - 宠物速度有上限（950 单位/秒）：鼠标可以被甩得比任何动物跑得都快，硬撑着追会让步频失控成抖动，改为以自身极速奔跑并在随后几帧内追上。
   - 覆盖全部步态：行走 / 奔跑 / 疾走 / 摇摆 / 蜿蜒 / 横移 / 跳跃 / 蹲踞弹跳 / 鸟类踱步 / 螃蟹侧行 / 海豹滑行 / 松鼠后腿，以及蛇、蜘蛛、昆虫等由骨架直接绘制的多足步态。
   - 附测量工具 `--measure`：按脚索引分别跟踪、以世界坐标判定接触，报告每个角色的**脚滑速度**（着地时脚在地面上的移动速度，期望值 0）、**离地时间占比**、**步幅**与**头部抖动**。当前全部 75 个有脚角色脚滑均为 0。
8. **物理毛线球、真实音效与省电帧率**
   - 支持抛甩/回弹毛线球，菜单栏还可抛出发条鼠、羽毛和毛绒鱼；内置 87 个真实 WAV 互动音效并支持音量/静音调节；静止或打盹时自动降至 30fps / 15fps 节省 CPU。
9. **桌面互动与多宠**
   - 桌面宠物和桌面玩具不拦截鼠标。从菜单栏或游乐场按钮抛出和收回玩具。等待或继续追逐在菜单栏切换。光标行为页可调跟随距离、平滑度、追逐速度和入睡等待，也可再放出一只宠物，同屏上限 1 到 4。
   - 控制中心打开时，空格暂停桌面宠物，Y 抛玩具，B 开关骨骼。全局暂停快捷键默认为 ⌃⌥⌘C，可改成 ⌃⌥⌘P 或 ⌃⇧⌘C。
   - 玩具落地后会停在附近的窗口顶栏；鼠标停一会儿后宠物会走过去玩。指针靠近屏幕边缘或天花板时，宠物可以沿边移动。同屏最多 4 只，可分别起名。
   - 语言可选中、英、法、日、西，也可把 `language.json` 放到 `~/Library/Application Support/Cat Cursor/` 自建对照表。

## 目录结构

```text
CatCursor/
├── build.sh                  # 一键原生编译、图标生成、音频打包与 ad-hoc 签名脚本
├── regress.sh                # 布局、解剖、界面与逻辑回归
├── Cargo.toml                # Rust 包与依赖
├── README.md                 # 项目说明文档
├── LICENSE                   # MIT
├── docs/screenshots/         # 控制中心与桌面宠物截图
├── Sounds/                   # 互动音效
└── src/
    ├── main.rs               # 入口与命令行开关
    ├── app.rs                # 菜单栏、全局快捷键 (⌃⌥⌘C) 与应用生命周期
    ├── model.rs              # 持久化配置与自定义样式存储
    ├── style.rs              # 内置角色与 DIY 样式数据模型
    ├── powers.rs             # 超级英雄的闪电、火焰、冰霜、震地、暗影与星光
    ├── species.rs            # 声明式物种描述层
    ├── catalog.rs            # 物种目录（中文名、英文名、分组、台词）
    ├── rig_profile.rs        # 由 profile 驱动的通用骨骼构建
    ├── pose.rs               # 动作状态与弹簧骨骼动力学
    ├── rig.rs                # 3D 投影骨骼与图元构建
    ├── renderer.rs           # Metal 渲染管线与自定义着色器
    ├── effects.rs            # 气泡/Zzz/爱心/星星/尘土/晕眩与骨骼
    ├── cat_view.rs           # Metal + CoreAnimation 实时视图
    ├── follower.rs           # 光标追踪、窗口顶栏攀爬与行为状态机
    ├── overlay.rs            # 桌面悬浮层、窗口扫描、毛线球与自适应帧率
    ├── still.rs              # 图标、缩略图与精灵图导出
    ├── studio.rs             # 左侧分页栏控制中心
    ├── theme.rs              # Telegram 浅色与深色主题及共用控件
    ├── sounds.rs             # AVAudioPlayer 音效管理
    ├── safety.rs             # 单帧出错跳过、崩溃时还原系统箭头
    └── checks/               # --layoutcheck / --logictest / --uicheck 等测量
```

## 编译与运行

```bash
# 编译当前架构（Apple Silicon / Intel 自动识别）并打包 build/CatCursor.app
./build.sh

# 如需编译通用二进制 (arm64 + x86_64)
./build.sh --universal

# 启动应用
open build/CatCursor.app

# 打一份 DMG。有开发者证书和公证凭据时会签名并公证，否则只做临时签名。
./dmg.sh

# 本地 Homebrew 配方
# brew install --build-from-source ./Formula/catcursor.rb

# 运行内置状态机逻辑自测
./build/CatCursor.app/Contents/MacOS/CatCursor --logictest

# 动画物理测量：报告每个角色的脚滑速度、离地占比、步幅与头部抖动
./build/CatCursor.app/Contents/MacOS/CatCursor --measure summary
./build/CatCursor.app/Contents/MacOS/CatCursor --measure 老虎      # 单个角色明细
./build/CatCursor.app/Contents/MacOS/CatCursor --measure speed     # 宠物实际移动速度分布

# 系统指针大小往返自测（测试结束后会还原原始值）
./build/CatCursor.app/Contents/MacOS/CatCursor --pointersize

# 指针颜色自测：写入颜色、确认窗口服务器真的重绘了指针、再还原
./build/CatCursor.app/Contents/MacOS/CatCursor --pointercolor

# 指针移动速度自测：写入跟踪速度、确认系统读到了、再还原
./build/CatCursor.app/Contents/MacOS/CatCursor --pointerspeed

# 渲染管线自检：CPU 与着色器的内存布局必须完全一致
./build/CatCursor.app/Contents/MacOS/CatCursor --layoutcheck

# 取景自检：每个角色的缩略图必须完整、不偏、不大不小
./build/CatCursor.app/Contents/MacOS/CatCursor --framingcheck

# 解剖自检：每个角色的头身比、颈长、腿数、面部坐标系必须符合它的物种
./build/CatCursor.app/Contents/MacOS/CatCursor --anatomy

# 身体波动自检：蛇和鱼的身体必须真的在波动
./build/CatCursor.app/Contents/MacOS/CatCursor --undulate

# 多足步态自检：蜘蛛与昆虫必须分两组交替迈步
./build/CatCursor.app/Contents/MacOS/CatCursor --multileg

# 站姿自检：火烈鸟必须单腿站立
./build/CatCursor.app/Contents/MacOS/CatCursor --stance

# 蹄型自检：马与驴是单趾，牛羊鹿与骆驼是偶蹄
./build/CatCursor.app/Contents/MacOS/CatCursor --hooves

# 特征自检：物种资料里声明的每一个特征都必须真的被画出来
./build/CatCursor.app/Contents/MacOS/CatCursor --features

# 腾空相自检：会跳的动物必须真的离地
./build/CatCursor.app/Contents/MacOS/CatCursor --air

# 界面自检：颜色、度量、对比度必须与 Telegram 官方一致
./build/CatCursor.app/Contents/MacOS/CatCursor --uicheck

# 界面颜色自检：界面里不得出现硬编码的颜色，必须全部取自调色板
./build/CatCursor.app/Contents/MacOS/CatCursor --uicolors

# 渲染耗时基准：逐个角色测每帧成本
./build/CatCursor.app/Contents/MacOS/CatCursor --bench 60

# 能力基线计分板（动作质量、脚滑、腾空、图元数与 100x 目标对照）
./build/CatCursor.app/Contents/MacOS/CatCursor --scorecard

# 声明式骨架/形态内核自检（猫 24 骨 / 章鱼 101 骨）与其运动范围、旧管线影子对比
./build/CatCursor.app/Contents/MacOS/CatCursor --skeletoncheck
./build/CatCursor.app/Contents/MacOS/CatCursor --rangeofmotion
./build/CatCursor.app/Contents/MacOS/CatCursor --motioncoverage
./build/CatCursor.app/Contents/MacOS/CatCursor --contactcheck
./build/CatCursor.app/Contents/MacOS/CatCursor --blendcheck
./build/CatCursor.app/Contents/MacOS/CatCursor --secondarycheck

# 渲染注册表自检：12 种图元 / 10 种材质 / 15 种花纹 / 540 个配方 / 10 层叠层全部经真实着色器渲染
./build/CatCursor.app/Contents/MacOS/CatCursor --renderregistry

# 内容迁移自检：82 个物种 / 105 个角色都有声明式内核定义，物种资料里的特征全部有对应骨架/形态声明
./build/CatCursor.app/Contents/MacOS/CatCursor --contentcheck

# 调试渲染
./build/CatCursor.app/Contents/MacOS/CatCursor --thumb 老虎 out.png   # 画廊缩略图取景
./build/CatCursor.app/Contents/MacOS/CatCursor --views 老虎 out.png   # 四视图
./build/CatCursor.app/Contents/MacOS/CatCursor --snappet out.png 老虎 # 桌面宠物实拍
```

### 渲染管线为什么需要自动检查

CPU 与 GPU 之间只有两次数据传递，而图元缓冲区是**直接 memcpy 进着色器内存**的。
两边各有一份结构体定义，字段必须完全一致——少一个或多一个，着色器不会报错，
它只是从错误的偏移量读取，于是角色被拉伸、错位。

这个缺陷真实发生过一次：给结构体加了一个测量用的字段，CPU 侧从 96 字节
变成 112 字节，而着色器仍然按 96 字节读，所有角色都被放大到 1.6 倍。

所以现在有两道自动检查：

| 命令 | 检查什么 |
|---|---|
| `--layoutcheck` | 逐字段比对 Rust 与 Metal 的结构体定义，字段数、名字、顺序、字节数都要一致 |
| `--framingcheck` | 把每个角色按画廊的方式渲染出来，量出它占了画面的多少、在不在正中间、有没有被裁掉 |
| `--anatomy` | 从骨架的世界坐标量头身比、颈长、腿数，并比对**面部坐标系**与实绘头半径 |
| `--undulate` | 量每个身体点的横向摆动与 S 形深度，确保蛇和鱼真的在波动 |
| `--multileg` | 按足端轨迹的**相关性**把腿分组，确认蜘蛛分成 4+4、昆虫分成 3+3 且两组错相 |
| `--stance` | 读同一瞬间着地的脚数，确认火烈鸟单腿、其余鸟双腿 |
| `--hooves` | 数每只脚底下的蹄瓣数，确认马驴单趾、牛羊鹿驼偶蹄 |
| `--features` | 问骨架「你到底画了什么」，与物种资料里声明的特征逐条比对 |
| `--air` | 读一个周期里身体离地的高度与着地脚数，确认会跳的动物真的腾空 |
| `--uicheck` | 逐键比对 20 个颜色、5 个度量与 6 组对比度，确认界面仍与 Telegram 官方设计系统一致 |
| `--uicolors` | 扫源码里的硬编码颜色，确认界面里的每个颜色都取自调色板（深色模式不会漏出白块） |
| `--pointercolor` | 写入指针颜色后，确认**窗口服务器实际画出来的指针**里真的有那个颜色，而不是只写进了偏好设置 |
| `--pointerspeed` | 写入跟踪速度后，确认系统读到了同一个值，并确认超范围的值被拉回边界 |
| `--bench` | 逐个角色测每帧渲染耗时，与 16.6 ms 的帧预算对照 |

两道检查都用**注入缺陷**验证过：把当初那个 bug 放回去，两道检查都会立刻报错。

### 动画物理的一条硬约束

一只脚踩在地面上时，它在**世界坐标系**里的速度必须为零。这是所有步态共同的
物理规则，也是「不滑步」的唯一判定标准。

设身体速度为 $v$、步态周期为 $T$，则一个周期内身体前进 $	ext{stride}=v\cdot T$。
若某脚在周期的前 $\sigma$ 比例内着地，则它在**身体坐标系**里必须后退
$\sigma\cdot	ext{stride}$，世界位移才为零。

两个几何限制决定了着地时长：

1. 腿长限制：着地行程不能超过腿能伸展的范围；
2. 着地占比限制：$\sigma\le 0.55$，保证总有脚在地面上。

因此多余的速度由**更多步数 + 更短着地**吸收，而不是拉长步幅——这与真实动物
从走变成小跑、再变成疾驰（gallop）的物理原因完全一致。

## 开源致谢

本项目以 MIT 协议开源项目 [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor) 为核心引擎底座进行深度融合与扩展，特此致谢原作者。本仓库以 MIT 协议发布，见 `LICENSE`。

## 权限与系统写入

- 窗口列表：用于顶栏攀爬。读不到时控制中心会提示，宠物仍跟随指针。
- 滚动与点击：用来触发翻滚、伸展和拍爪，不记录按键内容。
- 指针大小、颜色、速度：只有打开对应开关后才会写入系统设置；关闭后只读取。
- 自定义贴纸：复制到 `~/Library/Application Support/Cat Cursor/`。

## Windows

上游 Cat Cursor 提供 Windows 包。当前仓库是 macOS 14+ 的 AppKit / Metal 实现，窗口层、菜单栏和系统指针写入都绑在 macOS 上。若要做 Windows 版，需要另起一套窗口与指针层，角色骨骼和动作数据可以复用。
