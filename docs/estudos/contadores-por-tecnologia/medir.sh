#!/usr/bin/env bash
# Caminho relativo: docs/estudos/contadores-por-tecnologia/medir.sh
#
# MT-55 e MT-56: prova e mede FA, HA, 7:3, 15:4 e 31:5 (feitos de FA, sem FA e so pela funcao) em
# ASIC (sky130 hd, canto tipico) e em FPGA (LUT6 da Xilinx e LUT4 do iCE40), com Yosys, ABC
# e o plugin GHDL. Roda na imagem publica hdlc/ghdl:yosys, a partir da raiz do repositorio:
#
#   E=docs/estudos/contadores-por-tecnologia
#   curl -sSL -o "$E/sky130_hd_tt.lib" https://raw.githubusercontent.com/The-OpenROAD-Project/OpenROAD-flow-scripts/master/flow/platforms/sky130hd/lib/sky130_fd_sc_hd__tt_025C_1v80.lib
#   docker run --rm -v "$PWD/$E:/e" hdlc/ghdl:yosys bash /e/medir.sh > "$E/resultados.txt"
#   python3 -I "$E/tabela.py" "$E/resultados.txt"
#
# Saida, uma linha por medida:
#   prova <a> <b> ok|FALHOU               equivalencia formal (SAT), todas as entradas
#   asic <top> <roteiro> <area> <atraso>  area em um^2 e atraso em ps (stime do ABC)
#   fpga <top> <familia> <luts> <niveis>  LUTs e LUTs no caminho mais longo, sem carry
set -uo pipefail
E=/e
L=$E/sky130_hd_tt.lib
cd $E/vhdl
[[ -f $L ]] || { echo "falta $L (ver o cabecalho)" >&2; exit 2; }

FA="full_adder.vhd"
declare -A ARQ=(
  [full_adder]="$FA" [half_adder]="half_adder.vhd"
  [counter_7_3]="$FA counter_7_3.vhd"
  [counter_15_4]="$FA counter_7_3.vhd counter_15_4.vhd"
  [counter_31_5]="$FA counter_7_3.vhd counter_15_4.vhd counter_31_5.vhd"
  [termo_7_3]="termo_7_3.vhd"
  [termo_15_4]="$FA termo_7_3.vhd termo_15_4.vhd"
  [termo_31_5]="$FA termo_7_3.vhd termo_15_4.vhd termo_31_5.vhd"
  [func_15_4]="$FA pop_7_3.vhd func_15_4.vhd"
  [func_31_5]="$FA pop_7_3.vhd func_15_4.vhd func_31_5.vhd"
  [pop_7_3]="pop_7_3.vhd" [pop_15_4]="pop_15_4.vhd" [pop_31_5]="pop_31_5.vhd"
)
le() { echo "ghdl --std=08 ${ARQ[$1]} -e $1"; }
limpa() { sed 's/\x1b\[[0-9;]*m//g'; }

prova() {  # $1 = referencia funcional, $2 = circuito
  if yosys -p "$(le "$1"); rename $1 gold; design -stash g; $(le "$2"); rename $2 gate; \
      design -copy-from g -as gold gold; flatten; miter -equiv -flatten -make_assert gold gate m; \
      hierarchy -top m; sat -verify -prove-asserts m" -m ghdl 2>&1 | limpa | grep -q 'SUCCESS!'; then
    echo "prova $1 $2 ok"
  else
    echo "prova $1 $2 FALHOU"
  fi
}

asic() {
  for r in $E/abc/r*.abc; do
    sc=$(tr -d '\n' < "$r" | sed 's/; /;/g; s/ /,/g')
    st=$(yosys -m ghdl -p "$(le "$1"); synth -flatten -top $1; abc -liberty $L -script +$sc" 2>&1 \
      | limpa | grep -E 'Area =.*Delay =' | tail -1)
    echo "asic $1 $(basename "$r" .abc) $(sed -E 's/.*Area = *([0-9.]+).*Delay = *([0-9.]+).*/\1 \2/' <<<"$st")"
  done
}

fpga() {
  for fam in xilinx ice40; do
    opt="-nocarry -abc9"; [[ $fam == xilinx ]] && opt="-noiopad $opt"
    out=$(yosys -q -m ghdl -p "$(le "$1"); synth_$fam -flatten $opt -top $1; \
      tee -o /dev/stdout stat; tee -o /dev/stdout ltp -noff" 2>&1)
    luts=$(grep -E '^\s+[0-9]+\s+.*(LUT[0-9]|SB_LUT4)' <<<"$out" | awk '{s+=$1} END{print s+0}')
    outras=$(grep -E '^\s+[0-9]+\s+.*(CARRY|MUXF)' <<<"$out" | awk '{s+=$1} END{print s+0}')
    niv=$(grep -m1 'Longest topological path' <<<"$out" | sed -E 's/.*length=([0-9]+).*/\1/')
    [[ $outras == 0 ]] || niv="$niv+$outras-celulas-largas"
    echo "fpga $1 $fam $luts $niv"
  done
}

{
  for p in "pop_7_3 counter_7_3" "pop_7_3 termo_7_3" "pop_15_4 counter_15_4" \
           "pop_15_4 termo_15_4" "pop_31_5 counter_31_5" "pop_31_5 termo_31_5" \
           "pop_15_4 func_15_4" "pop_31_5 func_31_5"; do
    prova $p &
  done
  # Controle: um termo_7_3 com y1 errado tem de ser recusado.
  sed 's/y1 <= (t2 and not t4) or t6;/y1 <= t2 or t6;/; s/termo_7_3/termo_errado/g' \
    termo_7_3.vhd > /tmp/termo_errado.vhd
  ARQ[termo_errado]=/tmp/termo_errado.vhd
  prova pop_7_3 termo_errado &
  wait
  for t in "${!ARQ[@]}"; do
    [[ $t == termo_errado ]] && continue
    { asic "$t"; fpga "$t"; } &
  done
  wait
} | sort
