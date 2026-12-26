"""Extract pinned assembler methods and actual assertions for host execution."""
import re
from pathlib import Path

src = Path("src/rsp/rsp_assembler.rs").read_text()
tests = Path("src/tests/rsp/op_vmov_vrcp.rs").read_text()
print("#![allow(dead_code, non_camel_case_types)]")
for name in "GPR VR Element E OP SpecialOP WC2OP CP2OP VectorOp".split():
    print("#[derive(Clone,Copy)]")
    print(re.search(r"enum " + name + r" \{.*?\n\}", src, re.S)[0])
print(Path("src/rsp/dmem_writer.rs").read_text().replace("use crate::rsp::spmem::SPMEM;", ""))
print("struct RSPAssembler {writer: DMEMWriter} impl RSPAssembler {")
for name in ("new write_special write_wc2 write_vector write_lqv write_sqv write_break "
             "write_vrcp write_vrcpl write_vrsq write_vrsql write_vrcph write_vrsqh").split():
    print(re.search(r"fn " + name + r"\(.*?\n    \}", src.split("impl RSPAssembler {")[1], re.S)[0])
print("}")
print(tests[tests.index("fn test_high_uses_output"):tests.index("pub struct HighUsesOutputVRCPTest")])
print("fn main(){")
cases = re.findall(r"test_high_uses_output\((0x\w+), (\|assembler\| \{.*?\})\)", tests, re.S)
assert len(cases) == 4
for value, emit in cases:
    print("exercise(%s, || test_high_uses_output(%s, %s));" % (value, value, emit))
print("}")
