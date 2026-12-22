#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

[Setup]
AppId={{B7F4E2A1-8C3D-4E9B-9A1F-6D2C5E8A4B10}}
AppName=VniCrab
AppVersion={#MyAppVersion}
AppVerName=VniCrab {#MyAppVersion}
AppPublisher=VniCrab
AppPublisherURL=https://github.com/andyzzz2026/vnicrab
AppSupportURL=https://github.com/andyzzz2026/vnicrab/issues
AppUpdatesURL=https://github.com/andyzzz2026/vnicrab/releases
DefaultDirName={autopf}\VniCrab
DefaultGroupName=VniCrab
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=vnicrab-setup
SetupIconFile=..\assets\vnicrab.ico
UninstallDisplayIcon={app}\vnicrab.exe
UninstallDisplayName=VniCrab
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
AppMutex=Local\VniCrabSingleInstance
CloseApplications=force

[Languages]
Name: "vietnamese"; MessagesFile: "compiler:Default.isl"

[Messages]
SetupWindowTitle=Cài đặt - %1
WelcomeLabel1=Chào mừng bạn đến với trình cài đặt [name]
WelcomeLabel2=Trình hướng dẫn sẽ cài đặt [name/ver] lên máy tính của bạn.%n%nBạn nên đóng các ứng dụng đang chạy trước khi tiếp tục.
ClickNext=Nhấn Tiếp tục (Next) để tiếp tục hoặc Hủy (Cancel) để thoát.
WizardSelectDir=Chọn thư mục cài đặt
SelectDirDesc=Bạn muốn cài đặt [name] vào đâu?
SelectDirLabel3=Trình cài đặt sẽ lưu [name] vào thư mục sau.
SelectDirBrowseLabel=Để tiếp tục, nhấn Tiếp tục (Next). Nếu muốn chọn thư mục khác, nhấn Duyệt (Browse).
WizardSelectTasks=Chọn tác vụ bổ sung
SelectTasksDesc=Bạn muốn thực hiện thêm những tác vụ nào?
SelectTasksLabel2=Chọn các tác vụ bổ sung mà bạn muốn thực hiện khi cài đặt [name], sau đó nhấn Tiếp tục (Next).
WizardReady=Sẵn sàng cài đặt
ReadyLabel1=Trình cài đặt đã sẵn sàng để cài đặt [name] lên máy tính của bạn.
ReadyLabel2a=Nhấn Cài đặt (Install) để bắt đầu, hoặc Quay lại (Back) để xem lại/thay đổi thiết lập.
WizardInstalling=Đang cài đặt
InstallingLabel=Vui lòng chờ trong khi trình cài đặt sao chép [name] lên máy tính của bạn.
FinishedHeadingLabel=Hoàn tất cài đặt [name]
FinishedLabelNoIcons=Trình cài đặt đã hoàn tất việc cài đặt [name] lên máy tính của bạn.
FinishedLabel=Trình cài đặt đã hoàn tất việc cài đặt [name]. Ứng dụng có thể được mở từ các biểu tượng đã tạo.
ClickFinish=Nhấn Hoàn tất (Finish) để thoát trình cài đặt.
ButtonBack=< &Quay lại
ButtonNext=&Tiếp tục >
ButtonInstall=&Cài đặt
ButtonFinish=&Hoàn tất
ButtonCancel=Hủy
ButtonBrowse=Du&yệt...
WizardSelectProgramGroup=Chọn thư mục Start Menu
ExitSetupTitle=Thoát trình cài đặt
ExitSetupMessage=Quá trình cài đặt chưa hoàn tất. Nếu thoát ngay, chương trình sẽ chưa được cài đặt.%n%nBạn vẫn muốn thoát?

[Tasks]
Name: "desktopicon"; Description: "Tạo biểu tượng trên màn hình Desktop"; GroupDescription: "Tác vụ bổ sung:"; Flags: unchecked
Name: "startup"; Description: "Tự động khởi động cùng Windows (chạy ẩn dưới khay hệ thống)"; GroupDescription: "Tác vụ bổ sung:"

[Files]
Source: "..\target\release\vnicrab.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\VniCrab"; Filename: "{app}\vnicrab.exe"
Name: "{autodesktop}\VniCrab"; Filename: "{app}\vnicrab.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VniCrab"; ValueData: """{app}\vnicrab.exe"" --minimized"; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\vnicrab.exe"; Description: "Khởi chạy VniCrab ngay"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'VniCrab');
  end;
end;
