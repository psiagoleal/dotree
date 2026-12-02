#!/usr/bin/env bash
# Caminho relativo: docs/estudos/contadores-por-tecnologia/quartus.sh
#
# MT-57: mede FA, HA, 7:3, 15:4 e 31:5 (feitos de FA, sem FA e so pela funcao) na placa DE2
# (Cyclone II EP2C35F672C6) com o Quartus II 13.0 Web Edition, a ultima versao que tem o
# Cyclone II. Os VHDL sao os mesmos do medir.sh, ja provados iguais a contagem por SAT.
# Roda no computador onde o Quartus esta instalado, a partir da raiz do repositorio:
#
#   E=docs/estudos/contadores-por-tecnologia
#   bash "$E/quartus.sh" > "$E/resultados-quartus.txt"
#   SO="full_adder half_adder" bash "$E/quartus.sh"     # so algumas celulas
#   python3 -I "$E/tabela.py" "$E/resultados.txt" "$E/resultados-quartus.txt"
#
# Cada celula e compilada duas vezes, com as opcoes padrao do Quartus:
#   - sozinha, como topo: area em LEs e atraso de pino a pino (tpd, de qualquer entrada a
#     qualquer saida), que inclui os buffers de entrada e saida e o roteamento ate os pinos;
#   - entre registradores (um na entrada e um na saida de cada sinal): o pior caminho da
#     saida de um registrador a entrada de outro, sem o tempo de saida (tCO) nem o de
#     preparo (tSU), ou seja, so a logica da celula e o roteamento dela.
#
# O posicionamento muda com a semente do fitter, e o atraso com ele: cada compilacao e
# repetida com as sementes de SEMENTES (padrao 1 2 3).
#
# Saida, uma linha por medida e semente, no modelo lento (pior caso) do TimeQuest:
#   quartus <top> <semente> <LEs> <funcoes combinacionais> <tpd pino a pino, ns> <celula, ns>
set -uo pipefail
Q=${QUARTUS13:-$HOME/altera/13.0/quartus/bin}
DISPOSITIVO=EP2C35F672C6
E=$(cd "$(dirname "$0")" && pwd)
# GUARDAR=<dir> guarda os projetos e os logs ali, para conferir no Quartus.
if [[ -n ${GUARDAR:-} ]]; then T=$GUARDAR; mkdir -p "$T"; else T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; fi
[[ -x $Q/quartus_sh ]] || { echo "falta o Quartus 13.0 em $Q (ou QUARTUS13)" >&2; exit 2; }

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
ORDEM=${SO:-"full_adder half_adder counter_7_3 termo_7_3 pop_7_3 counter_15_4 termo_15_4 func_15_4
  pop_15_4 counter_31_5 termo_31_5 func_31_5 pop_31_5"}

# Portas da entidade: "in" ou "out", uma por linha, na ordem em que aparecem.
portas() {
  awk -v e="$1" -v modo="$2" '
    $0 ~ "^entity " e " is" {dentro = 1; next}
    dentro && /^end/ {dentro = 0}
    dentro && $0 ~ (":[ ]*" modo "[ ]") {
      sub(/:.*/, ""); gsub(/[ ,]+/, " "); n = split($0, v, " ")
      for (i = 1; i <= n; i++) if (v[i] != "") print v[i]
    }' "$E/vhdl/${3}"
}

# Invólucro com registradores: d -> a (registrador) -> celula -> b -> q (registrador).
involucro() {  # $1 = top, $2 = arquivo da entidade
  local ins outs ni no mapa i
  mapfile -t ins < <(portas "$1" in "$2")
  mapfile -t outs < <(portas "$1" out "$2")
  ni=${#ins[@]}; no=${#outs[@]}; mapa=""
  for i in "${!ins[@]}"; do mapa+="${ins[$i]} => a($i), "; done
  for i in "${!outs[@]}"; do mapa+="${outs[$i]} => b($i), "; done
  cat <<VHD
library ieee;
use ieee.std_logic_1164.all;
entity reg_$1 is
    port (clk : in std_logic; d : in std_logic_vector($((ni - 1)) downto 0);
          q : out std_logic_vector($((no - 1)) downto 0));
end reg_$1;
architecture rtl of reg_$1 is
    signal a : std_logic_vector($((ni - 1)) downto 0);
    signal b : std_logic_vector($((no - 1)) downto 0);
begin
    process (clk) begin
        if rising_edge(clk) then a <= d; q <= b; end if;
    end process;
    u : entity work.$1 port map (${mapa%, });
end architecture rtl;
VHD
}

SEMENTES=${SEMENTES:-1 2 3}

compila() {  # $1 = diretorio, $2 = topo, demais = arquivos VHDL; usa $semente
  local d=$1 topo=$2; shift 2
  mkdir -p "$d"
  {
    echo "project_new -overwrite $topo"
    echo "set_global_assignment -name FAMILY \"Cyclone II\""
    echo "set_global_assignment -name DEVICE $DISPOSITIVO"
    echo "set_global_assignment -name TOP_LEVEL_ENTITY $topo"
    echo "set_global_assignment -name VHDL_INPUT_VERSION VHDL_2008"
    echo "set_global_assignment -name SEED $semente"
    for f in "$@"; do echo "set_global_assignment -name VHDL_FILE $f"; done
    [[ -f $d/$topo.sdc ]] && echo "set_global_assignment -name SDC_FILE $topo.sdc"
    echo "project_close"
  } > "$d/criar.tcl"
  (cd "$d" && "$Q/quartus_sh" -t criar.tcl > /dev/null 2>&1 \
     && "$Q/quartus_sh" --flow compile "$topo" > compila.log 2>&1)
}

for top in $ORDEM; do
for semente in $SEMENTES; do
  arqs=(${ARQ[$top]}); ultimo=${arqs[-1]}

  # 1. Sozinha: LEs e tpd de pino a pino.
  d=$T/$top-$semente; mkdir -p "$d"; for f in "${arqs[@]}"; do cp "$E/vhdl/$f" "$d/"; done
  if ! compila "$d" "$top" "${arqs[@]}"; then echo "quartus $top $semente FALHOU"; continue; fi
  cat > "$d/tpd.tcl" <<'TCL'
project_open [lindex $argv 0]
create_timing_netlist
update_timing_netlist
puts "TPD [lindex [report_path -from [all_inputs] -to [all_outputs] -npaths 1] 1]"
delete_timing_netlist
project_close
TCL
  (cd "$d" && "$Q/quartus_sta" -t tpd.tcl "$top" > tpd.log 2>&1)
  sumario="$d/$top.fit.summary"
  le=$(sed -nE 's/^Total logic elements : ([0-9,]+) .*/\1/p' "$sumario" | tr -d ,)
  cf=$(sed -nE 's/^ *Total combinational functions : ([0-9,]+) .*/\1/p' "$sumario" | tr -d ,)
  tpd=$(awk '/^TPD /{print $2}' "$d/tpd.log")

  # 2. Entre registradores: da saida do registrador de entrada a entrada do de saida.
  r=$T/reg_$top-$semente; mkdir -p "$r"; for f in "${arqs[@]}"; do cp "$E/vhdl/$f" "$r/"; done
  involucro "$top" "$ultimo" > "$r/reg_$top.vhd"
  echo 'create_clock -name clk -period 20 [get_ports clk]' > "$r/reg_$top.sdc"
  if ! compila "$r" "reg_$top" "${arqs[@]}" "reg_$top.vhd"; then
    echo "quartus $top $semente FALHOU"; continue
  fi
  cat > "$r/cel.tcl" <<'TCL'
project_open [lindex $argv 0]
create_timing_netlist
read_sdc
update_timing_netlist
puts "CEL [lindex [report_path -from [get_registers {a[*]}] -to [get_registers {q*}] -npaths 1] 1]"
delete_timing_netlist
project_close
TCL
  (cd "$r" && "$Q/quartus_sta" -t cel.tcl "reg_$top" > cel.log 2>&1)
  cel=$(awk '/^CEL /{print $2}' "$r/cel.log")
  echo "quartus $top $semente ${le:-?} ${cf:-?} ${tpd:-?} ${cel:-?}"
done
done
