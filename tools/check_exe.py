"""Lists what Unbreakables.exe asks Windows for, and fails if it could read keys,
hook input, look at the screen or other programs, or use a network.
Run:  python tools/check_exe.py [path to exe]"""
import pathlib, struct, sys

exe = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).parent.parent / "dist/Unbreakables.exe")
b = exe.read_bytes()
u16 = lambda o: struct.unpack_from("<H", b, o)[0]
u32 = lambda o: struct.unpack_from("<I", b, o)[0]
u64 = lambda o: struct.unpack_from("<Q", b, o)[0]
text = lambda o: b[o:b.index(b"\0", o)].decode()
pe = u32(0x3C)
opt = pe + 24
assert u16(opt) == 0x20B, "expected a 64-bit program"
sections = [struct.unpack_from("<4I", b, opt + u16(pe + 20) + 40 * i + 8) for i in range(u16(pe + 6))]

def off(rva):
    for size, va, raw_size, raw in sections:
        if va <= rva < va + max(size, raw_size):
            return rva - va + raw
    raise ValueError(hex(rva))

imports = {}
d = off(u32(opt + 112 + 8))
while u32(d + 12):
    dll, names = text(off(u32(d + 12))).lower(), []
    t = off(u32(d) or u32(d + 16))
    while u64(t):
        v = u64(t)
        names.append(f"#{v & 0xffff}" if v >> 63 else text(off(v & 0x7FFFFFFF) + 2))
        t += 8
    imports.setdefault(dll, []).extend(names)
    d += 20

# CreateToolhelp32Snapshot itself is allowed: Rust's crash reporter uses it, with
# Module32FirstW, to list this program's own parts. Listing other programs needs
# the Process32 functions, which are forbidden here.
# Some linked functions look worse than they are. GetWindowText and GetForegroundWindow are
# used on the app's own windows and to see whether one of them is in front; GetDC is for
# drawing in them and measuring text. The microphone and camera checks go through COM, which
# this list cannot show: see src/sense.rs.
# This reads the list of linked functions. It cannot see one looked up by name at run time.
BAD_FUNCTIONS = ["SetWindowsHook", "SetWinEventHook", "GetAsyncKeyState", "GetKeyState", "GetKeyboardState", "RegisterRawInput", "GetRawInput", "RegisterHotKey",
    "SendInput", "BlockInput", "OpenProcess", "ReadProcessMemory", "WriteProcessMemory", "CreateRemoteThread", "EnumWindows", "EnumProcesses", "Process32First", "Process32Next", "Thread32First", "Heap32",
    "QueryFullProcessImageName", "OpenClipboard", "GetClipboardData", "LockWorkStation", "RegSetValue", "RegCreateKey", "AdjustTokenPrivileges", "PrintWindow",
    "BitBlt", "StretchBlt", "GetPixel", "GetDIBits", "GetClassName", "WTSEnumerateProcesses",
    "waveIn", "CreateProcess", "WinExec", "InternalGetWindowText", "keybd_event", "mouse_event", "MiniDump"]
BAD_LIBRARIES = ["ws2_32", "wininet", "winhttp", "urlmon", "dnsapi", "iphlpapi", "psapi", "mswsock", "netapi32", "rasapi32", "bluetooth"]
# Whatever is not on this list has not been looked at yet. After reading why a new function
# is needed, add it with:  python tools/check_exe.py <exe> --accept
known_file = pathlib.Path(__file__).with_name("allowed_functions.txt")
linked = sorted(f"{dll}: {n}" for dll, names in imports.items() for n in names)
if "--accept" in sys.argv:
    known_file.write_text("\n".join(linked) + "\n", encoding="utf-8")
known = set(known_file.read_text(encoding="utf-8").split("\n")) if known_file.exists() else set()
found = [f"{dll}: {n}" for dll, names in imports.items() for n in names if any(x in n for x in BAD_FUNCTIONS)]
found += [f"not looked at yet: {x}" for x in linked if x not in known]
if u32(opt + 112 + 8 * 13):
    found.append("functions are loaded late, which this check does not list")
found += [dll for dll in imports if any(dll.startswith(x) for x in BAD_LIBRARIES)]
for dll in sorted(imports):
    print(f"{dll}: {', '.join(sorted(imports[dll]))}")
print()
print("PROBLEM: " + "; ".join(found) if found else "OK: no hooks, key reading, screen or clipboard reading, other-program access, registry writing or network functions are linked, and nothing that is not in allowed_functions.txt.")
print("What this cannot see: functions looked up by name while the app runs, and what it does through COM objects\n(the microphone and camera checks, Startup shortcut and screen reader names). For those, read src/sense.rs,\nsrc/startup.rs and read_out and spoken_name in src/forms.rs.")
sys.exit(bool(found))
