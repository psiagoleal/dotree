# Caminho relativo: docs/estudos/contadores-por-tecnologia/tabela.py
"""MT-55 e MT-56: tabelas do estudo a partir de resultados.txt (medir.sh), em A_FA e T_FA,
e os conjuntos de custos medidos que o dotree usa, em centesimos.

Cada medida e dividida pela do FA no mesmo fluxo: mesmo roteiro do ABC no ASIC, mesma
familia no FPGA. Uso: python3 -I tabela.py resultados.txt
"""

import sys
from collections import defaultdict

ORDEM = ["half_adder", "counter_7_3", "termo_7_3", "pop_7_3", "counter_15_4", "termo_15_4",
         "func_15_4", "pop_15_4", "counter_31_5", "termo_31_5", "func_31_5", "pop_31_5"]
# Cada conjunto usa uma arquitetura de 7:3 so, e o 15:4 e o 31:5 sao feitos dela, como no
# VHDL que o dotree gera com aquele conjunto (VHD-12).
CONJUNTOS = {
    "asicSky130": ("asic", "r6", ["half_adder", "termo_7_3", "termo_15_4", "termo_31_5"]),
    "fpgaLut6": ("fpga", "xilinx", ["half_adder", "pop_7_3", "func_15_4", "func_31_5"]),
    "fpgaLut4": ("fpga", "ice40", ["half_adder", "pop_7_3", "func_15_4", "func_31_5"]),
}
CAMPOS = ["ha", "c73", "c154", "c315"]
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

print("\nConjuntos do dotree, em centesimos de A_FA e T_FA (FA = 100 e 100):\n")
for nome, (tec, fluxo, celulas) in CONJUNTOS.items():
    if tec == "asic":
        fa_a, fa_t = asic[fluxo]["full_adder"]
        med = {t: asic[fluxo][t] for t in celulas}
    else:
        fa_a, fa_t = fpga[fluxo]["full_adder"]
        fa_t = int(fa_t)
        med = {t: (fpga[fluxo][t][0], int(fpga[fluxo][t][1].split("+")[0])) for t in celulas}
    pares = [f"{c}Area: {round(100 * med[t][0] / fa_a)}, {c}Delay: {round(100 * med[t][1] / fa_t)}"
             for c, t in zip(CAMPOS, celulas)]
    print(f"- {nome}: " + "; ".join(pares))
