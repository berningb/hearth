"""Refresh the local Hearth reference catalog after source changes."""
import ctypes, time, os, traceback
from ctypes import wintypes as wt
from hearth_refs import P, V, W, CACHE, refresh


def watch():
    CACHE.mkdir(parents=True, exist_ok=True)
    k=ctypes.WinDLL('kernel32',use_last_error=True)
    first=k.FindFirstChangeNotificationW
    first.argtypes=[wt.LPCWSTR,wt.BOOL,wt.DWORD];first.restype=wt.HANDLE
    roots=[P/'assets',P/'src',V,W]
    hs=[first(str(root),True,0x1B) for root in roots]
    arr=(wt.HANDLE*len(hs))(*hs)
    if ctypes.c_void_p(-1).value in hs:raise ctypes.WinError(ctypes.get_last_error())
    k.FindNextChangeNotification.argtypes=[wt.HANDLE]
    k.WaitForMultipleObjects.restype=wt.DWORD
    def wait(ms):
        n=k.WaitForMultipleObjects(len(arr),arr,False,ms)
        if n==258:return False
        if n>=len(arr) or not k.FindNextChangeNotification(hs[n]):raise ctypes.WinError(ctypes.get_last_error())
        return True
    status=CACHE/'watch.txt'
    while True:
        try:
            data=refresh()
            msg=f"PID {os.getpid()} | {len(data['cards'])} cards | {len(data['issues'])} differences | {data['checked']} checked | {data['reused']} cached | {data['stamp']}"
            if not status.exists() or status.read_text()!=msg:status.write_text(msg)
            delay=300000
        except Exception:
            status.write_text(traceback.format_exc()[-1000:],encoding='utf8')
            delay=15000
        if wait(delay):
            until=time.monotonic()+4
            while time.monotonic()<until and wait(850):pass
if __name__=='__main__':watch()
