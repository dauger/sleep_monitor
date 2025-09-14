use winapi::um::winuser::{PostMessageW, HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER};

fn main() {
    unsafe {
        PostMessageW(
            HWND_BROADCAST,
            WM_SYSCOMMAND,
            SC_MONITORPOWER,
            2, // 2 = Power off the monitor, 1 = Low power, -1 = On
        );
    }
}