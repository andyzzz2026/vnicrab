<div align="center">

<img src="assets/vnicrab.png" alt="VniCrab Icon" width="120" />

<h1>VniCrab</h1>

<p><strong>Bộ gõ tiếng Việt siêu nhẹ cho Windows, viết bằng Rust và Win32 API thuần.</strong></p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Platform: Windows 10/11 (x64)" />
  <img src="https://img.shields.io/badge/Language-Rust%202024-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Language: Rust 2024" />
  <img src="https://img.shields.io/badge/Binary%20Size-~392%20KB-22B8E6?style=flat-square" alt="Binary Size: ~392 KB" />
  <img src="https://img.shields.io/badge/RAM-~2.7%20MB-2ECC71?style=flat-square" alt="RAM: ~2.7 MB" />
  <img src="https://img.shields.io/badge/Input%20Modes-Telex%20%7C%20VNI-E74C3C?style=flat-square" alt="Input Modes: Telex | VNI" />
</p>

<p>
  <a href="https://github.com/andyzzz2026/vnicrab/releases/latest/download/vnicrab-setup.exe">
    <img src="https://img.shields.io/badge/T%E1%BA%A3i%20b%E1%BA%A3n%20c%C3%A0i%20%C4%91%E1%BA%B7t-vnicrab--setup.exe-22B8E6?style=for-the-badge&logo=windows&logoColor=white" alt="Tải bản cài đặt vnicrab-setup.exe cho Windows" />
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/andyzzz2026/vnicrab/releases/latest/download/vnicrab-portable.exe">
    <img src="https://img.shields.io/badge/T%E1%BA%A3i%20b%E1%BA%A3n%20Portable-vnicrab--portable.exe-2ECC71?style=for-the-badge&logo=windows&logoColor=white" alt="Tải bản Portable vnicrab-portable.exe cho Windows" />
  </a>
</p>

<p>
  <sub>Bản Cài đặt có trình hướng dẫn từng bước (hỗ trợ cài không cần quyền Admin hoặc All Users) • Bản Portable chỉ 1 file <code>.exe</code> chạy ngay • <a href="https://github.com/andyzzz2026/vnicrab/releases">Xem tất cả bản phát hành (Releases)</a></sub>
</p>

</div>

---

## Giới thiệu

**VniCrab** là bộ gõ tiếng Việt hiện đại dành cho Windows, được viết hoàn toàn bằng **Rust** kết hợp trực tiếp **Win32 API (`windows-sys`)**. Dự án không sử dụng bất kỳ framework nặng nào (không Electron, WebView2, .NET hay Qt), nhờ đó đạt kích thước file thực thi siêu nhỏ, độ trễ gõ phím thấp, an toàn bộ nhớ và mức tiêu thụ RAM cực kỳ tiết kiệm.

### Tính năng nổi bật

- **Hỗ trợ đầy đủ Telex & VNI**: Sử dụng bảng mã Unicode dựng sẵn (NFC) cho toàn bộ nguyên âm và dấu thanh tiếng Việt.
- **Tùy chọn bỏ dấu kiểu mới & kiểu cũ**: Dễ dàng chuyển đổi giữa kiểu đặt dấu mới (*hòa, thúy*) và kiểu cũ (*hoà, thuý*).
- **Tự động tạm tắt trong Terminal & IDE**: Tự động nhận diện cửa sổ đang focus và tạm ngưng bỏ dấu để không làm hỏng lệnh hoặc code khi làm việc trong:
  - `Windows Terminal` (`windowsterminal.exe`), `Command Prompt` (`cmd.exe`), `PowerShell` (`powershell.exe`, `pwsh.exe`)
  - `Visual Studio Code` (`code.exe`), `IntelliJ IDEA` (`idea64.exe`), `PyCharm` (`pycharm64.exe`), `Visual Studio` (`devenv.exe`)
- **Chống lặp chữ trên ô Autocomplete**: Xử lý ổn định khi gõ trên thanh địa chỉ trình duyệt (`Chrome`, `Edge`, `Brave`, `Firefox`, `Opera`, `Vivaldi`) và `Excel`.
- **Giao diện Dark Mode mượt mà**: Vẽ trực tiếp bằng Win32 GDI, hỗ trợ **Per-Monitor DPI v2**, hiệu ứng chuyển đổi mượt mà cho công tắc và nút chế độ gõ, cùng khả năng tùy chỉnh phím tắt tự do (mặc định **`Alt + Z`**).
- **Ổn định khi chạy nền**:
  - Đảm bảo chỉ chạy duy nhất một tiến trình (Single Instance) — mở lại sẽ tự hiện cửa sổ cài đặt.
  - Biểu tượng System Tray trực quan hiển thị trạng thái Bật/Tắt/Tạm dừng trong Dev App.
  - Hỗ trợ khởi động cùng Windows với tham số `--minimized`.
  - Tự động giải phóng bộ nhớ Working Set khi ẩn xuống khay hệ thống.
  - Tự động phục hồi keyboard hook sau khi máy tính **Sleep/Resume** hoặc **Explorer restart**.
- **Kiến trúc tối ưu độ trễ**: Thread hook bàn phím (`WH_KEYBOARD_LL`) được tách riêng hoàn toàn khỏi UI thread; mọi trạng thái nóng đều đọc lock-free qua các biến `Atomic*` (không phát sinh Disk I/O trong đường xử lý phím).

---

## Giao diện

<div align="center">
  <table>
    <tr>
      <td align="center" rowspan="2">
        <img src="assets/screenshots/settings.png" alt="Giao diện cài đặt VniCrab" width="320" /><br />
        <sub><strong>Cửa sổ cài đặt Dark Mode</strong></sub>
      </td>
      <td align="center">
        <img src="assets/screenshots/tray-icon.png" alt="Biểu tượng càng cua dưới System Tray" width="210" /><br />
        <sub><strong>Biểu tượng dưới System Tray</strong></sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="assets/screenshots/tray-menu.png" alt="Menu chuột phải System Tray" width="220" /><br />
        <sub><strong>Menu chuột phải chuyển nhanh Telex / VNI</strong></sub>
      </td>
    </tr>
  </table>
</div>

---

## Benchmarks so sánh với UniKey

Số liệu được đo thực tế trên cùng một hệ thống (**Windows 11 Pro**, CPU **AMD Ryzen 7 PRO 5850U**) khi cả hai ứng dụng đều đang chạy nền ở System Tray (không mở cửa sổ cài đặt):

| Tiêu chí | VniCrab `v0.1.1` | UniKeyNT `4.3.4.0` | Ghi chú / Chênh lệch |
| :--- | :---: | :---: | :--- |
| **Dung lượng file `.exe`** | **377 KB** (`386,048 B`) | 1.21 MB (`1,272,216 B`) | Nhỏ gọn hơn **~3.3x** (~70%) |
| **RAM (Working Set)** | **2.66 MB** | 13.93 MB | Nhẹ hơn **~5.2x** (~81% ít RAM hơn) |
| **RAM (Private Bytes)** | **1.55 MB** | 2.49 MB | Ít hơn **~38%** |
| **Số Handles** | **143** | 176 | Ít tài nguyên hệ thống hơn |
| **Số Threads** | 2 | 2 | 1 UI/Tray + 1 Hook |
| **Tự động tắt trong IDE / Terminal** | **Có sẵn (8 app)** | Không | Không cần bấm tắt thủ công khi code |
| **Kiến trúc & An toàn bộ nhớ** | **Rust + Win32 thuần** | C++ (Win32) | Memory-safe, lock-free hook |

> **Lưu ý**: Mức RAM Working Set của VniCrab thấp nhờ chủ động gọi `SetProcessWorkingSetSize` khi ẩn cửa sổ xuống System Tray. Bảng trên giữ nguyên số liệu đo trên `v0.1.1`; bản `v0.1.2` chuyển sang `opt-level = "s"` nên dung lượng thực thi là **391.5 KB** (`400,896 B`).

### Tự kiểm chứng trên máy của bạn

Bạn có thể chạy lệnh PowerShell sau để đo trực tiếp dung lượng file và mức tiêu thụ tài nguyên của cả hai ứng dụng khi đang chạy nền:

```powershell
# Kiểm tra dung lượng file thực thi
Get-Item .\target\release\vnicrab.exe, "C:\path\to\UniKeyNT.exe" |
    Select-Object Name, Length

# Kiểm tra RAM, Handles và Threads
Get-Process -Name vnicrab, UniKeyNT |
    Select-Object Name,
        @{N='WS_MB';E={[math]::Round($_.WorkingSet64/1MB,2)}},
        @{N='Private_MB';E={[math]::Round($_.PrivateMemorySize64/1MB,2)}},
        Handles,
        @{N='Threads';E={$_.Threads.Count}} |
    Format-Table -AutoSize
```

---

## Hướng dẫn sử dụng nhanh

1. Chọn một trong hai phiên bản ở đầu trang:
   - **Bản Cài đặt ([`vnicrab-setup.exe`](https://github.com/andyzzz2026/vnicrab/releases/latest/download/vnicrab-setup.exe))**: Mở trình hướng dẫn cài đặt từng bước (chọn thư mục, tạo shortcut Start Menu / Desktop, tùy chọn khởi động cùng Windows và hỗ trợ gỡ cài đặt trong Windows Settings). Mặc định cài cho người dùng hiện tại (không cần quyền Admin), có tùy chọn cài cho *All Users*.
   - **Bản Portable ([`vnicrab-portable.exe`](https://github.com/andyzzz2026/vnicrab/releases/latest/download/vnicrab-portable.exe))**: Tải 1 file `.exe` duy nhất và mở chạy trực tiếp, không cần cài đặt.
2. Nhấn phím tắt mặc định **`Alt + Z`** (có thể thay đổi trong cửa sổ cài đặt) hoặc **click chuột trái** vào biểu tượng càng cua dưới System Tray để bật/tắt tiếng Việt.
3. **Click chuột phải** vào biểu tượng System Tray để chuyển nhanh giữa `Telex` / `VNI`, mở cửa sổ cài đặt hoặc thoát chương trình.
4. Cấu hình của người dùng được tự động lưu tại:
   ```text
   %APPDATA%\vnicrab\config.json
   ```
5. Khi muốn chạy ẩn thẳng xuống khay hệ thống (ví dụ khi khởi động cùng Windows), truyền thêm tham số:
   ```powershell
   .\vnicrab.exe --minimized
   ```

---

## Hướng dẫn tự Build từ mã nguồn

### Yêu cầu hệ thống

- Hệ điều hành: **Windows 10 / 11 (64-bit)**.

### Bước 1: Cài đặt công cụ và thư viện cần thiết

1. **Git** — Tải từ [git-scm.com](https://git-scm.com/) hoặc cài nhanh qua `winget`:
   ```powershell
   winget install Git.Git
   ```

2. **Visual Studio Build Tools (C++ Build Tools + Windows 10/11 SDK)** — Bắt buộc để có MSVC linker (`link.exe`) và công cụ biên dịch tài nguyên `rc.exe` (được `build.rs` sử dụng để biên dịch `assets/vnicrab.rc` và nhúng icon `assets/vnicrab.ico` vào `vnicrab.exe`).
   - **Cách 1 (Visual Studio Installer)**: Chọn workload **Desktop development with C++**, đảm bảo đã tích chọn **MSVC v143 build tools** và **Windows 10/11 SDK**.
   - **Cách 2 (`winget`)**:
     ```powershell
     winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```

3. **Rust Toolchain (`rustup`, `rustc`, `cargo`) phiên bản `>= 1.85`** — Bắt buộc tối thiểu `1.85` do `Cargo.toml` sử dụng `edition = "2024"`.
   - Tải từ [rustup.rs](https://rustup.rs/) hoặc cài nhanh qua `winget`:
     ```powershell
     winget install Rustlang.Rustup
     ```
   - Mở lại terminal sau khi cài và kiểm tra phiên bản:
     ```powershell
     rustc --version
     cargo --version
     ```

4. **Các thư viện (Crates) phụ thuộc** (được `cargo` tự động tải và liên kết tĩnh khi build — **không cần cài đặt thêm thư viện C/C++ hay file DLL ngoài**):
   - `windows-sys` (`0.59`): Gọi trực tiếp Win32 API (Hook, GDI, DWM, Shell Tray, Registry, HiDPI, Threading...).
   - `serde` (`1`) & `serde_json` (`1`): Đọc/ghi file cấu hình JSON.
   - `dirs` (`5`): Xác định thư mục cấu hình `%APPDATA%` chuẩn trên Windows.

### Bước 2: Clone mã nguồn, chạy test và biên dịch Release

```powershell
git clone https://github.com/andyzzz2026/vnicrab.git
cd vnicrab

# Chạy toàn bộ unit test và integration test
cargo test

# Biên dịch bản Release (đã tối ưu opt-level="s", LTO, strip, panic="abort")
cargo build --release
```

### Bước 3: Chạy file thành phẩm

Sau khi biên dịch hoàn tất, file thực thi nằm tại `target\release\vnicrab.exe`:

```powershell
# Mở ứng dụng kèm cửa sổ cài đặt
.\target\release\vnicrab.exe

# Chạy ẩn trực tiếp xuống System Tray
.\target\release\vnicrab.exe --minimized
```

### Đóng gói cả 2 bản phát hành (Portable + Installer)

Để tự tạo cả hai file `dist\vnicrab-portable.exe` và `dist\vnicrab-setup.exe`, cài thêm **Inno Setup 6**:

```powershell
winget install --id JRSoftware.InnoSetup --exact
```

Sau đó chạy script đóng gói:

```powershell
.\scripts\build-release.ps1
```

Script sẽ tự động đọc phiên bản từ `Cargo.toml`, biên dịch bản Release, sao chép bản Portable và đóng gói bộ cài đặt Wizard bằng Inno Setup 6, đồng thời in dung lượng và mã hash SHA-256 của cả hai file trong thư mục `dist\`.

---

## Cấu trúc mã nguồn

| Đường dẫn | Vai trò |
| :--- | :--- |
| `src/engine.rs` | Bộ xử lý bỏ dấu tiếng Việt (Telex / VNI, Unicode NFC, kiểu dấu mới/cũ). |
| `src/hook.rs` | Thread `WH_KEYBOARD_LL` / `WH_MOUSE_LL`, khóa Single Instance, phát hiện Dev App & Autocomplete App, gửi phím bằng `SendInput`. |
| `src/ui.rs` | Giao diện cài đặt Dark Mode vẽ bằng Win32 GDI, hỗ trợ Per-Monitor DPI v2 và animation mượt mà. |
| `src/tray.rs` | Quản lý biểu tượng System Tray, tooltip trạng thái và menu chuột phải. |
| `src/config.rs` | Cấu trúc cấu hình (`AppConfig`, `HotkeyConfig`, `InputMode`), danh sách ứng dụng Dev/Autocomplete và serialize JSON. |
| `src/state.rs` | Trạng thái chia sẻ giữa UI/Tray và Hook thread thông qua các biến atomic lock-free. |
| `src/startup.rs` | Đọc/ghi khóa Registry `HKCU\...\Run` cho tính năng khởi động cùng Windows. |
| `src/icons.rs` | Nhúng dữ liệu RGBA cho icon ứng dụng và icon khay hệ thống. |
| `build.rs` & `assets/` | Script tìm `rc.exe`, biên dịch `assets/vnicrab.rc` và nhúng `assets/vnicrab.ico` vào binary. |
| `installer/vnicrab.iss` | Script Inno Setup 6 đóng gói bộ cài đặt Windows Wizard từng bước (`vnicrab-setup.exe`). |
| `scripts/build-release.ps1` | Script PowerShell tự động build và đóng gói cả 2 bản Portable & Installer kèm mã SHA-256. |
| `tests/vietnamese_ime.rs` | Bộ integration test kiểm tra logic gõ tiếng Việt. |
