# Windows visual-fix6 本机复测（2026-11-13）

对象：quickpick-gpui-visual-fix6-2026-11-13.zip，GPUI 0.1.4，独立目录 gpui-visual-fix6/snapshot。**重置导航、已测反馈状态、IME和Chrome截图回归通过；按钮快速进出仍有闪烁，完整验收未通过。** 候选已正常退出，原文件恢复和精确清理完成，ZIP/NSIS已重新生成并静态校验。未覆盖正式安装，未外部发布。

## 按钮与重置结果

英语深色下，用户检查普通分类、标题图标和重置，分别确认：

- 悬停明显；原位按住至少0.5秒，底色/描边明显。
- 短点击松开有淡出；按住拖出、框外松开有反馈且无误触发。
- 快速进出无粘住、位移，但有闪烁。因此按钮反馈仍未通过，不能由状态函数测试或静态画面覆盖实屏失败。

用户要求所有按钮按压增加缩放动画。这是相对第32号说明及当前GPUI“禁止尺寸、缩放、位移反馈”的明确体验变更期望，单独列为后续修改输入；本轮仅验收，应用源码保持不变。

鼠标重置：导航滚至右端、点击Appearance后Reset，首次捕获General正文顶部且General标签可见，英语默认草稿文案正常。证据 screenshots/visual-fix6/reset-mouse-first-general-visible.png。重置后磁盘设置哈希不变，合成服务计数0，见reset-unsaved-validation.json。

键盘重置由用户实屏确认：右端Appearance，Tab聚焦Reset后Enter，首次General正文顶部和General标签均可见。关闭重开首次外观Dark/Acrylic70及英语文案无异常。自动Tab焦点未获得可靠证据，键盘通过来自用户实际操作。General语言草稿仍为System Language符合默认草稿约束，外观回滚不要求恢复全部业务草稿；已更正先前提问中的错误判据。

以上不代表中英文浅深、全部按钮类别、减少动画、失活或禁用/加载矩阵已通过。

## IME与Chrome截图回归

用户确认中文IME候选期间Enter只上屏不提交，Ctrl+Enter返回Stage5 synthetic input response；输入/结果窗标题拖动、固定/取消固定及关闭后重开清空全部正常。

在Chrome本地合成页，用户确认动画继续、选区移动、八方向缩放、Enter保持遮罩正常；文字提取和图片翻译各返回Stage5 synthetic vision response。

用户明确点击Copy后的剪贴板图片629×150，94,350像素。精确色值red16,350、green30,000、blue30,000、white18,000；other0、overlay_border_blue0。中间行顺序E02020→208020→2040E0→FFFFFF正确。此项仅证明本次指定合成矩形的GUI复制，不能扩展到其他几何或所有截图无覆盖。证据phase2/clipboard-validation.json。未保存剪贴板原图、真实文本或AI请求正文。

本地服务最终4请求/4完成/0拒绝/0活动，input1、vision3，见phase2/service-final.json。用户明确确认两类视觉结果；第三次视觉请求只保留计数，不推断其业务来源。Alt+0、Alt+3、Alt+4在已测路径有实际证据；自动Alt+2未获得可靠结果，不宣称四路入口全部通过。

## 取消检查边界

用户按要求最后执行Alt+3→框选合成页→Enter→Esc，再正常退出。人工操作前至退出后剪贴板序号426→442，未满足“区间不变”，见phase2/cancel-validation.json。此区间约157秒，包含取消和退出等操作，没有精确关联遮罩生命周期或写入来源，因此既不能认定取消动作导致写入，也不能将取消隐私验收计为通过。精确零捕获/零写入仍待受控补证。

## 来源、保留与Windows检查

输入ZIP 5,073,840字节，SHA-256 03A7BF6D0FB63361C9267AD4758E8BE8B8BE73FAF2B4A6C9303021999744845E。177项路径/链接检查通过，manifest176文件长度和哈希匹配。fix5原报告及15张合成截图另存 ../baseline-visual-fix5，不作为fix6实测证据。

112项应用/脚本/Cargo文件结束时与输入manifest匹配。相对fix5仅app.rs/main.rs/ui.rs/motion_button.rs修改并新增button_feedback.rs；Cargo.lock、core/platform和脚本不变。私有full_acceptance.rs保留，SHA-256 45BD3B0B5C451D1DC11F80A26CACC114B696A119C36FE331D3B3E8AF5F0B1D3D，见source-preservation.json。

Windows11专业版10.0.26200，Culture/UICulture zh-CN，候选窗口DPI96。fmt、全目标Clippy（-D warnings）、73项Windows测试（49 core、4私有、5 HTTP、7 GPUI、8 platform）、MSVC Release和20项工具夹具通过。原打包脚本再次完整执行检查并通过。日志build-validation.txt、script-validation.txt、package-build.txt。

## 原文件恢复与清理

fix5的五原文件独立恢复复核、精确私有备份清理、进程/监听复核及ZIP/NSIS重打包已在fix6启动前补齐，其按钮失败结论保持，详见fix5第31号报告及本轮baseline中的report-final.md。

fix6第一阶段PID20656，临时en/dark/acrylic70和9494本地合成模型。AI回归前磁盘配置已不满足完整合成模型/URL检查，服务请求0，未提交AI；正常退出恢复后再开始第二阶段，未在运行中覆盖配置。第一阶段五原文件存在性、哈希、UTC时间刻度独立核对通过。初次字符串比较受PowerShell JSON自动转DateTime影响，改用UTC ticks核对通过，未改原文件掩盖差异。见restoration-phase1.json。

第二阶段同一EXE，PID17688，新建独立备份，三路模型/URL核对为本地合成服务。正常退出夹具返回0；五原文件存在性、哈希、时间戳独立核对全部匹配，见restoration-phase2.json。两阶段仅备份加密密钥字节，不解密或输出真实密钥。恢复后分别精确删除五个备份文件和恢复清单，再删除空私有备份目录。

合成服务正常终止，桌面夹具发送Alt+F4。独立进程/监听检查候选0、合成夹具0、9494监听0，两私有备份均不存在，见cleanup-validation.json。窗口自动化列表有旧条目残留，不以其代替独立进程复核。正式安装未改，候选未重启。

## 本轮产物

产物目录 target/gpui-candidate/artifacts，静态校验package-validation.json通过：

| 产物 | 字节 | SHA-256 |
| --- | ---: | --- |
| release/quickpick.exe | 14,173,184 | F924A199FC1AEECF4BDEA69C08B2FC363084E1ADAA666AA12C766F99DBE83518 |
| QuickPick_0.1.4_gpui_candidate_x64.zip | 7,659,139 | 00DC713874A50CE282503D061B1B178515A6B22B1F75CFEF908DB5BB028F4DAE |
| QuickPick_0.1.4_gpui_candidate_x64_setup.exe | 4,289,312 | 394ECFDEF97451D6E42B53F2FEB9452EB6048E674D98C82C3179E98332C3608F |

包内EXE与实屏所测一致，937文件、516第三方依赖声明。校验覆盖哈希、x64 GUI头和许可证文件存在性；不等于发布者真实性、许可审计、NSIS内部载荷或安装/升级/卸载执行通过。

## 未完成事项

优先处理快速进出闪烁，并按用户新增反馈评估/实现按压缩放。其余按钮类别/选中/禁用/加载/失活/减少动画、中英文浅深全矩阵、单独调大尺寸及本轮滚动复测、125/150/200%DPI、更多窗口材质生命周期、Alt+2及完整工具矩阵继续待验。fix5滚动通过范围不自动沿用为fix6全矩阵。

精确取消零捕获/零写入、性能完整基线、隔离安装/升级/回滚/卸载/无WebView2、多屏仍未闭环；本机无可测副屏。保留旧GUI和正式安装，本轮不发布或覆盖现有Release附件。
