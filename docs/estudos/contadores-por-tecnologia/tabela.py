# Caminho relativo: docs/estudos/contadores-por-tecnologia/tabela.py
"""MT-55: tabelas do estudo a partir de resultados.txt (medir.sh), em A_FA e T_FA.

Cada medida e dividida pela do FA no mesmo fluxo: mesmo roteiro do ABC no ASIC, mesma
familia no FPGA. Uso: python3 -I tabela.py resultados.txt
"""

import sys
from collections import defaultdict

ORDEM = ["half_adder", "counter_7_3", "termo_7_3", "pop_7_3", "counter_15_4", "termo_15_4",
         "pop_15_4", "counter_31_5", "termo_31_5", "pop_31_5"]
ROTEIROS = {"r4": "area (map -a)", "r6": "atraso (map, upsize, dnsize)"}

asic = defaultdict(dict)
fpga = defaultdict(dict)
provas = []
for linha in open(sys.argv[1], encoding="utf-8"):
    c = linha.split()
    if c[0] == "asic" and len(c) == 5:
        asic[c[2]][c[1]] = (float(c[3]), float(c[4]))
    elif c[0] == "fpga":
        fpga[c[2]][c[1]] = (int(c[3]), c[4])
    elif c[0] == "prova":
        provas.append(c[1:])

print("Provas formais (SAT, todas as entradas):")
for a, b, v in provas:
    print(f"- {b} = {a}: {v}")

for r, nome in ROTEIROS.items():
    fa_a, fa_t = asic[r]["full_adder"]
    print(f"\nASIC sky130 hd, roteiro {r}, {nome}: FA = {fa_a:.2f} um2, {fa_t:.0f} ps\n")
    print("| Celula | Area (um2) | Atraso (ps) | A_FA | T_FA |")
    print("|---|---:|---:|---:|---:|")
    for t in ORDEM:
        a, d = asic[r][t]
        print(f"| {t} | {a:.2f} | {d:.0f} | {a / fa_a:.2f} | {d / fa_t:.2f} |")

for fam in ("xilinx", "ice40"):
    fa_l, fa_n = fpga[fam]["full_adder"]
    print(f"\nFPGA {fam}: FA = {fa_l} LUT, {fa_n} nivel\n")
    print("| Celula | LUTs | Niveis | A_FA | T_FA |")
    print("|---|---:|---:|---:|---:|")
    for t in ORDEM:
        l, n = fpga[fam][t]
        niv = n.split("+")[0]
        print(f"| {t} | {l} | {n} | {l / fa_l:.2f} | {int(niv) / int(fa_n):.2f} |")
