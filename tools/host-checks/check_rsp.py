"""Trace the source-level register to DMEM mapping with one bad output at a time."""
import re
import sys
from pathlib import Path

source = Path("src/tests/rsp/op_vmov_vrcp.rs").read_text()
body = source.split("fn test_high_uses_output<", 1)[1].split("pub struct", 1)[0]
outputs = re.findall(r"write_vr(?:cp|sq)h\(VR::(V\d+),", body)
stores = re.findall(r"write_sqv\(VR::(V\d+), E::_0, (0x\w+),", body)
reads = re.findall(r"SPMEM::read\((0x\w+)\) >> 16\) as u16, expected_result", body)
assert outputs == ["V2", "V3", "V4", "V5"]
assert len(reads) == len(stores) == 4
observed = [dict((addr, reg) for reg, addr in stores)[addr] for addr in reads]
missed = [bad for bad in outputs if all(reg != bad for reg in observed)]
print(sys.argv[1], "checked", observed, "missed", missed)
if sys.argv[1] == "original":
    assert missed == ["V5"]
else:
    assert observed == outputs
