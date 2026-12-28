# Lists what an exe imports and fails on the things Windows 7 does not have.
import sys

import pefile

# DLLs that Windows 7 lacks altogether, by the start of their names.
MISSING_DLLS = ("api-ms-win-core-winrt", "api-ms-win-core-synch-l1-2", "api-ms-win-core-path",
                "api-ms-win-shcore", "bcryptprimitives", "combase", "d3d12",
                "vcruntime", "api-ms-win-crt")
# Functions newer than Windows 7 inside DLLs that it does have.
MISSING_FUNCTIONS = {"GetSystemTimePreciseAsFileTime", "GetDpiForWindow", "GetDpiForSystem",
                     "GetSystemMetricsForDpi", "AdjustWindowRectExForDpi", "SetThreadDescription",
                     "EnableNonClientDpiScaling", "SetProcessDpiAwarenessContext",
                     "CoIncrementMTAUsage", "WaitOnAddress", "ProcessPrng"}

pe = pefile.PE(sys.argv[1])
bad = []
for attr in ("DIRECTORY_ENTRY_IMPORT", "DIRECTORY_ENTRY_DELAY_IMPORT"):
    for entry in getattr(pe, attr, []):
        dll = entry.dll.decode().lower()
        names = sorted(i.name.decode() if i.name else f"#{i.ordinal}" for i in entry.imports)
        print(f"{dll}: {' '.join(names)}")
        if attr == "DIRECTORY_ENTRY_IMPORT":
            bad += [f"{dll}!{n}" for n in names if dll.startswith(MISSING_DLLS) or n in MISSING_FUNCTIONS]
if bad:
    sys.exit("Not on Windows 7: " + ", ".join(bad))
print("No known Windows 8+ imports.")
