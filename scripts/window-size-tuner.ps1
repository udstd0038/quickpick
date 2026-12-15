# QuickPick 窗口尺寸调节器（一次性辅助工具）
# 用法：powershell -ExecutionPolicy Bypass -File scripts\window-size-tuner.ps1
# 结果：覆盖写入 D:\DeepSeekHarness\Project\quickpick\window-sizes.json
# 拖动窗口边框改变尺寸，标题栏实时显示「宽×高」（划词只调高度），点「保存」写入 JSON。
param(
    [string]$Output = 'D:\DeepSeekHarness\Project\quickpick\window-sizes.json'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

Add-Type -ReferencedAssemblies System.Windows.Forms,System.Drawing @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Text;
using System.Windows.Forms;

public sealed class WindowSizeTuner {
    static readonly Dictionary<string, Entry> saved = new Dictionary<string, Entry>();
    static string outputPath;
    static int open;

    sealed class Entry { public bool adaptive; public int width; public int height; }

    sealed class TunableWindow : Form {
        readonly string key;
        readonly string label;
        readonly bool heightOnly;

        public TunableWindow(string key, string label, int w, int h, bool heightOnly,
                             int x, int y, string placeholderText) {
            this.key = key;
            this.label = label;
            this.heightOnly = heightOnly;

            Text = label;
            FormBorderStyle = FormBorderStyle.Sizable;
            StartPosition = FormStartPosition.Manual;
            Location = new Point(x, y);
            ClientSize = new Size(w, h);
            if (heightOnly) {
                MinimumSize = new Size(w, 16);
                MaximumSize = new Size(w, 1200);
            } else {
                MinimumSize = new Size(180, 100);
            }

            var ph = new Label {
                Text = placeholderText,
                TextAlign = ContentAlignment.MiddleLeft,
                BackColor = Color.FromArgb(0xF2, 0xF2, 0xF2),
                ForeColor = Color.FromArgb(0x88, 0x88, 0x88),
                Dock = DockStyle.Fill,
                Padding = new Padding(12, 8, 12, 8),
            };
            Controls.Add(ph);

            var btn = new Button {
                Text = "保存",
                Size = new Size(64, 26),
                Anchor = AnchorStyles.Top | AnchorStyles.Right,
                BackColor = Color.FromArgb(0x2F, 0x80, 0xED),
                ForeColor = Color.White,
                FlatStyle = FlatStyle.Flat,
            };
            btn.Location = new Point(Math.Max(w - 72, 0), 6);
            btn.Click += OnSave;
            Controls.Add(btn);
            btn.BringToFront();

            Resize += OnResize;
            UpdateTitle();
        }

        void OnResize(object s, EventArgs e) { UpdateTitle(); }

        void UpdateTitle() {
            Text = heightOnly
                ? label + " — 高 " + ClientSize.Height + "（宽自适应）"
                : label + " — " + ClientSize.Width + "×" + ClientSize.Height;
        }

        void OnSave(object s, EventArgs e) {
            var entry = new Entry();
            if (heightOnly) {
                entry.adaptive = true;
                entry.height = ClientSize.Height;
            } else {
                entry.adaptive = false;
                entry.width = ClientSize.Width;
                entry.height = ClientSize.Height;
            }
            saved[key] = entry;
            WriteJson();
            Text = heightOnly
                ? label + " — 已保存 高 " + ClientSize.Height + " ✓"
                : label + " — 已保存 " + ClientSize.Width + "×" + ClientSize.Height + " ✓";
        }
    }

    static void WriteJson() {
        var sb = new StringBuilder();
        sb.Append('{');
        int i = 0;
        foreach (var kv in saved) {
            if (i++ > 0) sb.Append(',');
            sb.Append('"').Append(kv.Key).Append("\":{\"width\":");
            if (kv.Value.adaptive) sb.Append("\"adaptive\"");
            else sb.Append(kv.Value.width);
            sb.Append(",\"height\":").Append(kv.Value.height).Append('}');
        }
        sb.Append('}');
        System.IO.File.WriteAllText(outputPath, sb.ToString(), new UTF8Encoding(false));
    }

    public static void Run(string outPath) {
        outputPath = outPath;
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);

        var f1 = new TunableWindow("result", "结果", 440, 360, false, 40, 120,
            "结果正文区（顶部语言方向条 + 下方翻译/总结/搜索结果）");
        var f2 = new TunableWindow("input", "输入翻译", 440, 360, false, 520, 120,
            "输入翻译（顶部语言方向条 + 下方输入框）");
        var f3 = new TunableWindow("selection", "划词", 440, 48, true, 1000, 120,
            "复制 · 翻译 · 总结 · 搜索");

        open = 3;
        Form[] forms = { f1, f2, f3 };
        foreach (var f in forms) {
            f.FormClosed += (s, e) => { if (--open <= 0) Application.Exit(); };
            f.Show();
        }
        Application.Run();
    }
}
'@

[WindowSizeTuner]::Run($Output)
