-- Caminho relativo: docs/estudos/contadores-por-tecnologia/vhdl/termo_15_4.vhd
-- termo_15_4 - contador 15:4 sem FA nos contadores de entrada: dois termo_7_3 (sem FA)
-- e a soma das duas contagens de 3 bits por 3 full_adder em serie, com x14 de vem-um
library ieee;
use ieee.std_logic_1164.all;
use work.all;

entity termo_15_4 is
    port (
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14 : in  std_logic;
        y0, y1, y2, y3 : out std_logic
    );
end termo_15_4;

architecture structural of termo_15_4 is
    component full_adder is
        port (x, y, z : in std_logic; s, k : out std_logic);
    end component full_adder;
    component termo_7_3 is
        port (x0, x1, x2, x3, x4, x5, x6 : in std_logic; y0, y1, y2 : out std_logic);
    end component termo_7_3;
    signal a0, a1, a2, b0, b1, b2, c1, c2 : std_logic;
begin
    CA : termo_7_3 port map (x0 => x0, x1 => x1, x2 => x2, x3 => x3, x4 => x4, x5 => x5, x6 => x6, y0 => a0, y1 => a1, y2 => a2);
    CB : termo_7_3 port map (x0 => x7, x1 => x8, x2 => x9, x3 => x10, x4 => x11, x5 => x12, x6 => x13, y0 => b0, y1 => b1, y2 => b2);
    FA1 : full_adder port map (x => a0, y => b0, z => x14, s => y0, k => c1);
    FA2 : full_adder port map (x => a1, y => b1, z => c1, s => y1, k => c2);
    FA3 : full_adder port map (x => a2, y => b2, z => c2, s => y2, k => y3);
end architecture structural;
