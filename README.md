# Threads TUI

[![Rust](https://img.shields.io/badge/Rust-1.100%2B-995126?logo=rust)](https://www.rust-lang.org/) [![crates.io](https://img.shields.io/crates/v/threads-cli?color=087f75)](https://crates.io/crates/threads-cli) [![Source](https://img.shields.io/badge/GitHub-threads--tui-24292f?logo=github)](https://github.com/Super1Windcloud/threads-tui)

**在終端機閱讀自己的 Threads 貼文。** 用方向鍵瀏覽近況，用 Markdown 寫草稿，在發布前先預覽。

[快速開始](#快速開始) · [鍵盤操作](#鍵盤操作) · [發文流程](#發文流程) · [指令速查](#指令速查) · [English overview](#english-overview)

```text
 Threads   My posts  2/3
╭─ Recent ─────────────────────╮╭─ Post ───────────────────────────────────────────╮
│  2026-12-27  Morning notes   ││ 2026-12-26T18:42:00+0000                         │
│› 2026-12-26  A quieter desk  ││                                                  │
│  2026-12-25  A winter walk   ││ A quieter desk                                   │
│                              ││ Today I moved my writing into the terminal.       │
│                              ││                                                  │
│                              ││ ID  123456789                                    │
╰──────────────────────────────╯╰──────────────────────────────────────────────────╯
 ↑↓ Select   Enter Read   r Refresh   q Quit
```

*介面示意，使用虛構貼文。寬螢幕並排顯示清單與內文，窄螢幕按 Enter 閱讀全文。*

## 快速開始

需要 Rust 1.100 或更新版本。安裝後的執行檔名稱為 `threads`。

```sh
cargo install threads-cli --locked
threads --version
```

1. 在 [Meta for Developers](https://developers.facebook.com/) 建立應用程式，加入 Threads API，取得 App ID 與 App Secret。
2. 將 OAuth 回呼網址設為 `https://localhost:8420/callback`。
3. 執行以下指令，依提示完成瀏覽器授權。

```sh
threads
```

互動模式下，若尚未登入或工作階段已過期，`threads` 會自動啟動 `threads auth login`。授權成功後直接顯示目前帳號最近 **20 篇**貼文。輸入或輸出連接管道時會改用文字表格，不會自動開啟登入流程。

> **選用自動回呼**　預設可手動貼回授權網址。`threads setup` 會建立本機 CA 並嘗試加入系統信任庫，可能需要管理員權限。只在接受此信任變更的裝置上執行。

## 鍵盤操作

| 按鍵 | 功能 |
| --- | --- |
| `↑` / `↓` 或 `k` / `j` | 上一篇 / 下一篇 |
| `Home` / `End` | 第一篇 / 最後一篇 |
| `Enter` | 切換全文與清單 |
| `PgUp` / `PgDn` | 在內文區捲動長文 |
| `r` | 重新讀取設定與貼文，盡量保留目前選取的貼文 |
| `Esc` | 關閉全文，在清單中則離開 |
| `q` / `Ctrl+C` | 離開 |

## 發文流程

先建立一份 Markdown 檔案，即可在未登入時試用預覽功能。

```sh
cat > draft.md <<'EOF'
---
title: "週末散步"
---

今天沿著河岸散步，遇見了今年第一群候鳥。
EOF

threads publish draft.md --dry-run
```

確認內容後執行 `threads publish draft.md`，程式會在送出前再次確認。若要附圖，可在 YAML 區塊加入 `image: "https://example.com/photo.jpg"`。發布成功後，位於草稿目錄的檔案會移至封存目錄。

要發布多篇串文，請在各段之間插入獨立一行的 `---`，再執行 `threads thread series.md --dry-run` 預覽。移除 `--dry-run` 即可進入發布流程。

## 指令速查

| 操作 | 指令 |
| --- | --- |
| 查看登入狀態或登出 | `threads auth status` · `threads auth logout` |
| 建立、列出、刪除草稿 | `threads draft new "標題"` · `threads draft list` · `threads draft delete FILE` |
| 列出最近的貼文 | `threads posts list --limit 10` |
| 篩選本次取得的貼文 | `threads posts list --limit 20 --since 2026-04-01` |
| 查看單篇或回覆 | `threads posts get ID` · `threads posts replies ID` |
| 個人檔案與貼文洞察 | `threads profile` · `threads insights ID` |
| 記錄 UTC 排程 | `threads schedule draft.md "2030-01-01 09:00:00"` |
| 查看所有選項 | `threads --help` |

請用 `posts list` 顯示的數字 ID 查詢貼文。排程指令目前只會寫入 `scheduled.json`，尚無背景程序在指定時間自動發布。

## 設定與開發

預設目錄為 `~/.threads-cli/`。使用 `threads --config-dir PATH` 可指定其他目錄，優先於環境變數 `THREADS_CLI_CONFIG_DIR`。

| 路徑 | 用途 |
| --- | --- |
| `config.json` | 帳號、App Secret 與存取權杖，以明文儲存 |
| `drafts/` · `archive/` | 草稿與已發布的封存檔 |
| `ca.pem` · `ca-key.pem` | 選用的本機 CA 憑證與私鑰 |

請勿分享設定檔、私鑰或授權回呼網址。

從原始碼執行時，專案使用 Rust 1.100.1。

```sh
git clone https://github.com/Super1Windcloud/threads-tui.git
cargo run --manifest-path threads-tui/Cargo.toml --locked
cargo test --manifest-path threads-tui/Cargo.toml --locked
```

## English overview

Install with `cargo install threads-cli --locked`. Configure your Meta Threads app with the redirect URI `https://localhost:8420/callback`, then run `threads`. Interactive mode starts OAuth automatically when you are signed out or your session has expired. Browse your 20 most recent posts with `j` and `k`, press Enter to read, and quit with `q`. Use `threads publish draft.md --dry-run` to preview a Markdown post locally.

## 授權

[LICENSE](https://github.com/Super1Windcloud/threads-tui/blob/main/LICENSE)
