"""Compare checked compact offsets in isolated builds."""
from pathlib import Path
import tempfile, shutil, subprocess, re, statistics, sys

Path("target").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir="target") as tmp:
    root = Path(tmp).resolve()
    for f in ["src", "tests"]:
        shutil.copytree(f,root/f)
    shutil.copy("README.md",root)
    manifest=Path("Cargo.toml").read_text().split("[target.")[0]
    (root/"Cargo.toml").write_text(manifest)
    shutil.copy("tools/width.rs",root/"src/main.rs")
    reader=root/"src/reader.rs"
    record=root/"src/record.rs"
    for width in ["usize","u32"]:
        if width=="u32":
            s=reader.read_text().replace("seps: Option<Vec<usize>>","seps: Option<Vec<u32>>")
            s,n=re.subn(r"seps.push\(([^;]+)\);",r"seps.push(u32::try_from(\1).unwrap());",s)
            assert n==6
            reader.write_text(s)
            s=record.read_text().replace("&'b [usize]","&'b [u32]").replace("Iter<'a, usize>","Iter<'a, u32>")
            s=s.replace("*self.ends.next()?","*self.ends.next()? as usize").replace("*self.ends.get(i)?","*self.ends.get(i)? as usize")
            s=s.replace("self.ends[i - 1] + 1","self.ends[i - 1] as usize + 1").replace("self.ends[idx - 2] + 1","self.ends[idx - 2] as usize + 1")
            s=s.replace("self.ends[i]\n","self.ends[i] as usize\n").replace("row.ends.to_vec()","row.ends.iter().map(|&x| x as usize).collect()").replace("self.ends.extend_from_slice(row.ends)","self.ends.extend(row.ends.iter().map(|&x|x as usize))")
            record.write_text(s)
        for feature in ["default","avx2"]:
            subprocess.run(["cargo","build","--offline","--release","--target-dir",str(root/"target")]+([] if feature=="default" else ["--features","avx2"]),cwd=root,check=True)
            shutil.copy(root/"target/release/helixtsv",root/(width+feature))
    results={}
    for i in range(6):
        order=["usizedefault","u32default","usizeavx2","u32avx2"]
        for exe in order if i%2==0 else reversed(order):
            for line in subprocess.check_output([root/exe,sys.argv[1]],text=True).splitlines():
                case,ns=line.split()
                results.setdefault((case,exe),[]).append(int(ns))
    for key,v in results.items():
        print(*key,statistics.median(v),*v)
