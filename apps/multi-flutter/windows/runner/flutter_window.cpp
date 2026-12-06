#include "flutter_window.h"

#include <dwmapi.h>
#include <flutter/standard_method_codec.h>

#include <optional>
#include <string>

#include "flutter/generated_plugin_registrant.h"

namespace {

// 直接使用数值，避免与 Windows SDK 已定义的枚举同名的二义性。
constexpr DWORD kDwmAttrDarkMode = 20;
constexpr DWORD kDwmAttrCornerPreference = 33;
constexpr DWORD kDwmAttrSystemBackdrop = 38;

constexpr int kDwmWindowCornerRound = 2;
constexpr int kDwmWindowCornerDefault = 1;
constexpr int kDwmBackdropNone = 1;
constexpr int kDwmBackdropMica = 2;

bool BoolArgument(const flutter::EncodableValue* arguments, bool fallback) {
  if (arguments == nullptr) {
    return fallback;
  }
  const bool* value = std::get_if<bool>(arguments);
  return value == nullptr ? fallback : *value;
}

std::string StringArgument(const flutter::EncodableValue* arguments) {
  if (arguments == nullptr) {
    return {};
  }
  const std::string* value = std::get_if<std::string>(arguments);
  return value == nullptr ? std::string() : *value;
}

}  // namespace

FlutterWindow::FlutterWindow(const flutter::DartProject& project)
    : project_(project) {}

FlutterWindow::~FlutterWindow() {}

bool FlutterWindow::OnCreate() {
  if (!Win32Window::OnCreate()) {
    return false;
  }

  RECT frame = GetClientArea();

  // The size here must match the window dimensions to avoid unnecessary surface
  // creation / destruction in the startup path.
  flutter_controller_ = std::make_unique<flutter::FlutterViewController>(
      frame.right - frame.left, frame.bottom - frame.top, project_);
  // Ensure that basic setup of the controller was successful.
  if (!flutter_controller_->engine() || !flutter_controller_->view()) {
    return false;
  }
  RegisterPlugins(flutter_controller_->engine());
  RegisterWindowEffects();
  SetChildContent(flutter_controller_->view()->GetNativeWindow());

  flutter_controller_->engine()->SetNextFrameCallback([&]() {
    this->Show();
  });

  // Flutter can complete the first frame before the "show window" callback is
  // registered. The following call ensures a frame is pending to ensure the
  // window is shown. It is a no-op if the first frame hasn't completed yet.
  flutter_controller_->ForceRedraw();

  return true;
}

void FlutterWindow::OnDestroy() {
  if (channel_) {
    channel_->SetMethodCallHandler(nullptr);
    channel_.reset();
  }
  if (flutter_controller_) {
    flutter_controller_ = nullptr;
  }

  Win32Window::OnDestroy();
}

/// DWM 外观：暗色边框/阴影、Win11 圆角与可选 Mica。
/// Flutter 内容面本身保持不透明，Mica 只影响系统合成的窗口边缘。
void FlutterWindow::RegisterWindowEffects() {
  channel_ = std::make_unique<flutter::MethodChannel<flutter::EncodableValue>>(
      flutter_controller_->engine()->messenger(), "gfs/window_effects",
      &flutter::StandardMethodCodec::GetInstance());
  channel_->SetMethodCallHandler(
      [this](const flutter::MethodCall<flutter::EncodableValue>& call,
             std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>>
                 result) {
        HWND hwnd = GetHandle();
        const std::string method = call.method_name();
        if (method == "setDark") {
          BOOL dark = BoolArgument(call.arguments(), true) ? TRUE : FALSE;
          DwmSetWindowAttribute(hwnd, kDwmAttrDarkMode, &dark,
                                sizeof(dark));
          result->Success();
        } else if (method == "setBackdrop") {
          const bool mica = StringArgument(call.arguments()) == "mica";
          int backdrop = mica ? kDwmBackdropMica : kDwmBackdropNone;
          DwmSetWindowAttribute(hwnd, kDwmAttrSystemBackdrop, &backdrop,
                                sizeof(backdrop));
          MARGINS margins = mica ? MARGINS{-1, -1, -1, -1}
                                 : MARGINS{0, 0, 0, 0};
          DwmExtendFrameIntoClientArea(hwnd, &margins);
          result->Success();
        } else if (method == "setRoundedCorners") {
          int preference = BoolArgument(call.arguments(), true)
                               ? kDwmWindowCornerRound
                               : kDwmWindowCornerDefault;
          DwmSetWindowAttribute(hwnd, kDwmAttrCornerPreference,
                                &preference, sizeof(preference));
          result->Success();
        } else {
          result->NotImplemented();
        }
      });
}

LRESULT
FlutterWindow::MessageHandler(HWND hwnd, UINT const message,
                              WPARAM const wparam,
                              LPARAM const lparam) noexcept {
  // Give Flutter, including plugins, an opportunity to handle window messages.
  if (flutter_controller_) {
    std::optional<LRESULT> result =
        flutter_controller_->HandleTopLevelWindowProc(hwnd, message, wparam,
                                                      lparam);
    if (result) {
      return *result;
    }
  }

  switch (message) {
    case WM_FONTCHANGE:
      flutter_controller_->engine()->ReloadSystemFonts();
      break;
  }

  return Win32Window::MessageHandler(hwnd, message, wparam, lparam);
}
