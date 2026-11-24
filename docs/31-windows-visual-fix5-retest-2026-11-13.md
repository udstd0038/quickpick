# Windows visual-fix5 阶段性复测（2026-11-13）

对象：`quickpick-gpui-visual-fix5-2026-11-13.zip`，GPUI0.1.4，独立目录 `gpui-visual-fix5/snapshot`。**已测滚动场景通过；按钮动效未通过，完整验收未通过。** 构建和68项测试通过，候选已正常退出，夹具报告原文件恢复；独立恢复复核、私有备份清理及重新打包尚未完成。

## 实屏结论

用户确认默认尺寸下七分类右侧轨道只在正文内，长页能到首末字段、短页无多余拖动区间。从中部抓滑块顶部/中部拖到两端并越过端点，抓取点稳定、不跳跃、边界正确。点击轨道、继续滚轮、导航横向拖到两端时，横纵互不影响。最大化→还原后轨道位置正常。单独调大尺寸的完整矩阵未明确回复，不能计入通过；中英文浅深和125/150/200%矩阵未完成。

按钮动效实屏仍失败：

- 除保存设置外，其他按钮悬停颜色太浅、不明显。
- 按压没有可见动画，拖出松开没有可见动画。
- 用户同时确认有颜色/描边过渡、无位置/尺寸变化、无闪烁或粘住按压。按状态分别记录，不能用“有过渡”覆盖按压/松开反馈不足。

另观察到限定导航问题：导航停在右端Appearance时，键盘Enter重置后正文回General，但General标签仍在可视范围外。证据 `reset-enter-english-general-nav-right.png`。点击分类正常回顶部的路径与此问题分别记录，未修改源码掩盖问题。

## 来源与保留

输入ZIP5,071,830字节，SHA-256 `62FE0DCD10CA43FFBCBE6F2A60ED51B298247D667F21DEE85BB510FA8048FCF1`。174项路径/链接检查通过；schema2 entries共173文件长度/SHA匹配。

相对本机fix4应用/脚本/Cargo比较，差异为app.rs/main.rs/ui.rs、新增motion_button.rs及full_acceptance_regression.rs的Windows阻塞夹具兼容调整。Cargo.lock及其他crates和脚本不变。私有full_acceptance.rs保留，SHA-256 `45BD3B0B5C451D1DC11F80A26CACC114B696A119C36FE331D3B3E8AF5F0B1D3D`。第28号原报告与18张fix4图另存 `../baseline-visual-fix4/`，不作本轮证据。

本轮应用源码未修改，结束时111项应用/脚本/Cargo清单全部匹配，见 `source-preservation.json`。本轮15张纯合成画面证据位于 `screenshots/visual-fix5/`，哈希见 `target/gpui-candidate/visual-fix5-reports/screenshot-index.json`。不改现有Release附件，不覆盖正式安装，保留旧GUI。

## 环境与Windows检查

Windows11 Pro10.0.26200，Culture/UICulture为zh-CN，系统DPI和已知候选主窗口DPI均96。环境与窗口DPI分别记录在 `environment.json`、`window-dpi.json`；不代表其他缩放已测。

fmt、全目标Clippy（-D warnings）、MSVC Release及68项测试通过：49 core、原full_acceptance 4、full_acceptance_regression 5、GPUI选项2、platform8。Windows HTTP兼容调整在本机执行且原断言保留。候选工具夹具20项通过。日志 `build-validation.txt`、`script-validation.txt`。

本轮EXE14,172,160字节，SHA-256 `3FF6CAF7F1DA78A7400869F3F3A2A66F08630F4800D2D78C7C4B3D2095AA0891`。尚未重新打包或校验本轮ZIP/NSIS，不沿用fix4或已发布附件哈希。

## 自动GUI与实屏证据边界

默认设置捕获422×601。通用页滚轮160/2000可到末尾Target Language，标题/导航/底部保存区固定。导航横向滚轮-500到左端时截图模型正文位置不变；通用页到下端后导航横向2000到右端，正文仍在底部。点击另一分类再回通用时正文回顶部。短Appearance页滚轮2000未产生额外位移。

初次捕获未见纵向滑块，指针移入右侧后仍未捕获；用户随后实屏明确“可见且可拖动”，并确认上述连续拖动矩阵，因此不把捕获缺失当作真实滑块缺失。自动横向滑块拖动(120,82)→(400,82)未观察到明确位移，不计为自动通过；用户另确认横向真实拖动首尾及横纵隔离。静态截图不证明连续抓取点或动画时间曲线。

键盘回归：反向Tab到Save，UIA明确焦点；Space触发Settings Saved，磁盘en/dark/acrylic70，合成服务当时计数0。即时/稳定图显示保存颜色回常态，位置尺寸未见变化，不证明完整70/140ms时间曲线。Tab到Reset，UIA明确焦点；Enter重置生成英语System Language等值，文件哈希不变。查看Appearance为Follow System100，不保存关闭后首次Alt+0重开为Dark70，英语无中文残留。

主要证据：`general-wheel-bottom-limit.png`、`navigation-right-general-remains-bottom.png`、`appearance-short-wheel-no-displacement.png`、`save-keyboard-focus.png`、`save-space-released-stable.png`、`reset-enter-english-general-nav-right.png`、`reset-reopen-dark70-english.png`。哈希比较见 `reset-unsaved-validation.json`。

## 当前退出恢复状态

用户在启动前正常退出已安装版QuickPick。候选PID18272使用独立目录和现有测试夹具，五个原文件已先备份，临时外观en/dark/acrylic70，三路AI仅指向127.0.0.1:8652固定合成服务。

后续“读取操作确认规则并查询本地合成计数”的需审批命令未执行：自动审批审核因额度限制未能完成，不是被判定不安全。未绕过审批查询服务/原配置。最后一次成功读取的服务计数为0，仅覆盖该时点；不能将未读取的整个最终区间写作0。

用户随后明确正常退出fix5。既有授权启动夹具返回退出码0，输出Original settings and encrypted key files restored with matching hashes，工作区会话报告为state=restored、original_files_restored=true。夹具按既有清单恢复settings.json、三个DPAPI文件和native-window-state.json，并设置原时间戳；**尚未独立复核当前文件存在性/哈希/时间戳**，不借用旧轮独立恢复证据。

本地合成服务既有会话已通过Ctrl+C终止，返回结束；合成桌面夹具已发送正常Alt+F4，随后窗口列表中候选与夹具均不再出现。未运行独立进程/监听复核，不写进程计数0。会话状态见 `session-status.json`。

本轮私有备份目录仍保留待核对清理，路径仅存报告目录 `pending-recovery.json`；未读取或输出其中内容。需在审批恢复后先核对五原文件，再清理该精确备份目录。原安装未覆盖，候选未重启。

## 剩余工作

先调整非保存按钮悬停可辨程度、按压/拖出松开的可见反馈，并处理重置后导航选中项未露出的状态，再复测新候选。本轮只做验收，应用源码保持原样。

本轮尚待：单独调大尺寸矩阵、中英文浅深/其他DPI、保存禁用/加载及更全按钮类别/固定状态/窗口失活、工具入口与截图工具栏隔离/透明根/四色复制、精确取消隐私。已完成默认及还原滚动不能推广到未测范围。

额度恢复后还需独立恢复复核、私有备份清理、进程/端口复核，并按第30号说明正常退出后运行原打包脚本、记录新EXE/ZIP/NSIS哈希并校验。当前没有本轮ZIP/NSIS交付，不将准备工作写成打包完成。隔离安装/升级/卸载/无WebView2、多屏及其他完整验收缺口继续保留。
