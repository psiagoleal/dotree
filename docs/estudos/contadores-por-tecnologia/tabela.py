# Caminho relativo: docs/estudos/contadores-por-tecnologia/tabela.py
"""MT-55 a MT-57: tabelas do estudo a partir de resultados.txt (medir.sh) e, se dado,
resultados-quartus.txt (quartus.sh), e os conjuntos de custos medidos que o dotree usa.

Os conjuntos relativos dividem cada medida pela do FA no mesmo fluxo (mesmo roteiro do ABC
no ASIC, mesma familia no FPGA) e ficam em centesimos de A_FA e T_FA. O da DE2 fica nas
unidades do Quartus, em centesimos de LE e de ns, com a mediana das sementes do fitter.
Uso: python3 -I tabela.py resultados.txt [resultados-quartus.txt]
"""

import statistics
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
portas = {}
nand2 = None
quartus = defaultdict(list)  # top -> [(LEs, tpd, celula)] por semente
for arquivo in sys.argv[1:]:
    for linha in open(arquivo, encoding="utf-8"):
        c = linha.split()
        if c[0] == "asic" and len(c) == 5:
            asic[c[2]][c[1]] = (float(c[3]), float(c[4]))
        elif c[0] == "fpga":
            fpga[c[2]][c[1]] = (int(c[3]), c[4])
        elif c[0] == "prova":
            provas.append(c[1:])
        elif c[0] == "portas":
            portas[c[1]] = (int(c[2]), int(c[3]))
        elif c[0] == "nand2":
            nand2 = float(c[1])
        elif c[0] == "quartus" and len(c) == 7:
            quartus[c[1]].append((int(c[3]), float(c[5]), float(c[6])))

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

if portas:
    fa_p = portas["full_adder"][0]
    print("\nPortas logicas de 2 entradas (o menor numero que o ABC achou; inversores a parte):\n")
    print("| Celula | Portas | Inversores | A_FA |")
    print("|---|---:|---:|---:|")
    for t in ["full_adder", "half_adder", "counter_7_3", "termo_7_3", "pop_7_3"]:
        p, i = portas[t]
        print(f"| {t} | {p} | {i} | {p / fa_p:.2f} |")

if nand2:
    print(f"\nASIC sky130 hd, roteiro r6, em portas equivalentes (NAND2 = {nand2:.4f} um2) e ns:\n")
    print("| Celula | Portas equivalentes | Atraso (ns) |")
    print("|---|---:|---:|")
    for t in ["full_adder"] + ORDEM:
        a, d = asic["r6"][t]
        print(f"| {t} | {a / nand2:.1f} | {d / 1000:.3f} |")

# MT-57: a DE2 (Cyclone II EP2C35F672C6) no Quartus II 13.0. O 7:3 so pela funcao: com a
# mesma area da rede de FA, e o 15:4 e o 31:5 feitos dele sao os mais rapidos.
DE2 = ["half_adder", "pop_7_3", "func_15_4", "func_31_5"]
if quartus:
    def mediana(t):
        v = quartus[t]
        return (statistics.median(x[0] for x in v), statistics.median(x[1] for x in v),
                statistics.median(x[2] for x in v), len(v))

    fa_le, fa_tpd, fa_cel, _ = mediana("full_adder")
    print(f"\nQuartus II 13.0, DE2 (EP2C35F672C6), modelo lento, mediana das sementes:")
    print(f"FA = {fa_le:g} LE, {fa_cel:.3f} ns entre registradores, {fa_tpd:.3f} ns de pino a pino\n")
    print("| Celula | LEs | Celula (ns) | Pino a pino (ns) | A_FA | T_FA (celula) | T_FA (pinos) | Sementes |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    for t in ["full_adder"] + ORDEM:
        le, tpd, cel, n = mediana(t)
        faixa = f"{min(x[2] for x in quartus[t]):.3f}-{max(x[2] for x in quartus[t]):.3f}"
        print(f"| {t} | {le:g} | {cel:.3f} ({faixa}) | {tpd:.3f} | {le / fa_le:.2f} | "
              f"{cel / fa_cel:.2f} | {tpd / fa_tpd:.2f} | {n} |")
    campos = ["fa"] + CAMPOS
    pares = []
    for c, t in zip(campos, ["full_adder"] + DE2):
        le, _, cel, _ = mediana(t)
        pares.append(f"{c}Area: {round(100 * le)}, {c}Delay: {round(100 * cel)}")
    print("\nConjunto quartusDe2, em centesimos de LE e de ns:\n")
    print("- quartusDe2: " + "; ".join(pares))
