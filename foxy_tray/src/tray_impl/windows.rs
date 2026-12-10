use windows_sys::Win32::{self};

fn create_window() {
    unsafe {
        let instance = Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
        debug_assert!(!instance.is_null());

        let window_class = windows_sys::w!("windows");

        let wc = Win32::UI::WindowsAndMessaging::WNDCLASSEXW {
            cbSize: todo!(),
            style: todo!(),
            lpfnWndProc: todo!(),
            cbClsExtra: todo!(),
            cbWndExtra: todo!(),
            hInstance: todo!(),
            hIcon: todo!(),
            hCursor: Win32::UI::WindowsAndMessaging::LoadCursorW(
                std::ptr::null_mut(),
                Win32::UI::WindowsAndMessaging::IDC_ARROW,
            ),
            hbrBackground: todo!(),
            lpszMenuName: todo!(),
            lpszClassName: todo!(),
            hIconSm: todo!(),
        };
    }
}
