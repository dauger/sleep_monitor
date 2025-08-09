use winapi::um::winuser::{SendMessageW, HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER};

fn main() {
    unsafe {
        SendMessageW(
            HWND_BROADCAST,
            WM_SYSCOMMAND,
            SC_MONITORPOWER,
            2, // 2 = Power off the monitor, 1 = Low power, -1 = On
        );
    }
}