# Windows visual-fix7 本机复测（2026-11-13）

对象：quickpick-gpui-visual-fix7-2026-11-13.zip，GPUI0.1.4，独立目录gpui-visual-fix7/snapshot。**已测连续按钮动效、表面缩放和相关回归通过；最小宽度结果窗控件重叠、划词工具栏缺少文字仍待修复，完整验收未通过。** 候选正常退出，原文件恢复与精确清理完成，ZIP/NSIS重打包并静态校验通过。未覆盖正式安装或现有Release附件。

## 实屏结果与待修复反馈

英语深色下，分类/标题图标/重置快速反复进出与连续点按不再闪烁。悬停、原位长按至少0.5秒、短点击松开、按住拖出及框外释放反馈连续，无粘住或误触发。用户明确澄清早先“反馈没有连续”为表述错误，实际反馈连续，不保留为失败。

指针停在按钮原边缘长按，用户确认背景/边框居中收缩、松开恢复；命中稳定，相邻控件不移动，文字清楚，图标按压不带动窗口。该实现为表面缩放，文字/图标保持原大小，实屏未测量96.5%的精确比例，不宣称整个内容树变换。

中英文×浅深主题下，分类/保存/重置快速进出、长按表面缩放和释放复原、文字清晰/位置稳定，用户确认全部正常。工具窗按钮快速进出/长按/释放连续无闪烁；截图工具栏动效和缩放也在已问场景正常。不能扩展为所有工具按钮的完整主题/禁用/加载/减少动画矩阵。

用户明确报告以下问题/修改期望，应用源码保持原样，未用其他通过项覆盖：

- 最小宽度结果窗固定按钮与右侧语言选项重叠，复测提取/翻译时再次确认。用户要求固定、关闭按钮放在语言选项上方，统一结果窗布局。
- Alt+2条形工具栏只有图标、缺少文本，用户要求改进文字呈现。selection-toolbar.png保留当前图标工具栏证据；不推断本轮新增了此问题。

## 重置、滚动与窗口回归

用户确认右端Appearance下Tab聚焦Reset并Enter，首次General正文顶部与General标签可见；鼠标Reset同测正常。Save可通过Tab到达。重置不保存，关闭重开后外观恢复先前保存的主题/材质/透明度，文案语言一致。未单独验证Save Space/Enter激活、禁用/加载及失败路径。

默认浅色General页自动滚轮2000到末尾Target Language，导航和底栏固定；导航横向2000到右端时正文仍在底部。证据general-light-bottom.png、navigation-right-body-bottom.png。用户另确认单独调大后正文/导航滚动、最大化→还原正常；不代表七分类全部滑块抓取/越界或其他DPI已测。

输入/结果窗固定/取消固定、拖动、关闭重开清空，用户补充确认正常；上述固定按钮布局重叠仍单列，不等同于固定功能失效。

## 合成取词、IME与Chrome截图

自动Alt+0刷新重试后打开设置。激活合成桌面已选文本，Alt+2打开QuickPick Selection，Translate经本地服务返回Stage5 synthetic text response1。截图selection-toolbar.png、synthetic-selection-result.png及service-after-selection.json支持此路径，不扩大为跨应用取词完整矩阵。

Alt+4中文IME输入“窗口测试”，候选Enter只上屏不提交，Ctrl+Enter返回Stage5 synthetic input response，用户明确通过。

Chrome本地四色页Alt+3，用户确认动画继续、选区移动、八方向缩放、Enter保持遮罩正常；工具栏长按/释放/快速进出与缩放正常，按钮点击不触发选区编辑。文字提取与图片翻译复核分别返回Stage5 synthetic vision response10、response11。

早期用户概括回复与服务vision1计数未充分对齐，已分别重测两入口取得上述明确合成响应，service-after-recheck.json及service-final.json最终11请求/11完成/0拒绝/0活动，text5、vision5、input1。请求计数用于支持隔离服务完成情况，不把未逐一归属的请求推断成更多功能通过。未记录请求正文、图像或真实密钥。

明确点击Copy后的合成剪贴板图片595×168、99,960像素，精确red15,288/green33,600/blue33,600/white17,472，other0、overlay_border_blue0，中间行顺序E02020→208020→2040E0→FFFFFF正确，见clipboard-validation.json。仅证明这次合成矩形的GUI复制，不代表全部截图几何或所有场景无覆盖。

## 取消检查边界

最后只执行Alt+3→框选合成页→Enter→Esc，再从托盘正常退出。前后约67秒人工区间剪贴板序号585→585，未观察到变化，见cancel-before.json、cancel-validation.json。区间包含退出且未精确关联遮罩生命周期，不能替代零捕获/零写入的精确证据。原fix6序号变化来源也未由本轮区间不变解释，隐私闸门继续待验。

## 来源、构建与证据保留

输入ZIP5,093,527字节，SHA-256 C73BE2C4282497A18658EA126E45E3893CBEFED27BC917437C10552189DCEAA2。179项安全路径/链接检查，manifest178文件长度/哈希核对通过，见provenance-validation.json。

相对fix6应用代码仅button_feedback.rs、motion_button.rs修改；core/platform、Cargo.lock和脚本不变。结束时112项应用/脚本/Cargo文件与输入manifest全部匹配，私有full_acceptance.rs保留，SHA-256 45BD3B0B5C451D1DC11F80A26CACC114B696A119C36FE331D3B3E8AF5F0B1D3D，见source-preservation.json。fix6原报告与1张合成证据另存../baseline-visual-fix6，不作为fix7通过证据。本轮5张合成截图在screenshots/visual-fix7，哈希见screenshot-index.json。

Windows11专业版10.0.26200，Culture/UICulture zh-CN，候选窗口DPI96。fmt、全目标Clippy（-D warnings）、76项Windows测试（49 core、4私有、5 HTTP、10 GPUI、8 platform）、MSVC Release及20项工具夹具通过。原build-gpui.ps1 -Package再次完整检查并通过。日志build-validation.txt、script-validation.txt、package-build.txt。

## 原文件恢复与清理

候选PID4668以独立en/dark/acrylic70和11789本地合成服务启动，三路URL/模型在AI前只读核对完整。设置矩阵保存仅用于本轮验收；原settings.json、三个DPAPI文件、native-window-state.json预先独立备份，未解密真实密钥。

用户正常退出，夹具退出码0并报告恢复。独立核对五原文件存在性、SHA-256和UTC时间刻度全部匹配，见restoration-validation.json。匹配后精确删除本轮五个备份文件及恢复清单，再删除空私有备份目录。合成服务Ctrl+C终止、桌面夹具正常Alt+F4关闭。独立复核候选0、夹具0、11789监听0、私有备份不存在，见cleanup-validation.json。正式安装未改，候选未重启。

## 产物与校验范围

目录target/gpui-candidate/artifacts，package-validation.json静态校验通过，EXE与实屏所测一致：

| 产物 | 字节 | SHA-256 |
| --- | ---: | --- |
| release/quickpick.exe | 14,171,648 | E2D90A2E594F2FDA2B1D1DFC0376D4461C2F2E8CBC75B5B75D4D63AAB459513C |
| QuickPick_0.1.4_gpui_candidate_x64.zip | 7,658,968 | 78AD4BE9032083E7E40A8562444A8DFD6BDA48B0E5E94997250FCDFA947F9E5B |
| QuickPick_0.1.4_gpui_candidate_x64_setup.exe | 4,291,850 | ADABB57AD9C1A136188ECC08356CF8637A889ABD9665681F0F86960676A80BFD |

包内937文件、516第三方依赖声明。校验覆盖哈希、x64 GUI头和许可证文件存在性；不等于发布者真实性、许可审计、NSIS内部载荷或安装/升级/卸载实际通过。本轮未安装或发布。

## 剩余验收

优先修复最小宽度结果窗固定/关闭与语言选项布局，并处理划词工具栏文字期望。已测动效通过不等于所有类别/主题/选中/禁用/加载/失活/减少动画完整通过。其他DPI、更多几何/材质生命周期、七分类滑块抓取完整矩阵、跨应用取词、完整性能、精确取消隐私、隔离安装/升级/回滚/卸载/无WebView2和多屏继续待验。本机无可测试副屏。保留旧GUI和正式安装。
