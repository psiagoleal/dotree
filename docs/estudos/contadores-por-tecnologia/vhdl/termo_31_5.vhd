-- Caminho relativo: docs/estudos/contadores-por-tecnologia/vhdl/termo_31_5.vhd
-- termo_31_5 - contador 31:5: dois termo_15_4 e a soma das duas contagens de 4 bits
-- por 4 full_adder em serie, com x30 de vem-um
library ieee;
use ieee.std_logic_1164.all;
use work.all;

entity termo_31_5 is
    port (
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15, x16, x17, x18, x19, x20, x21, x22, x23, x24, x25, x26, x27, x28, x29, x30 : in  std_logic;
        y0, y1, y2, y3, y4 : out std_logic
    );
end termo_31_5;

architecture structural of termo_31_5 is
    component full_adder is
        port (x, y, z : in std_logic; s, k : out std_logic);
    end component full_adder;
    component termo_15_4 is
        port (x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14 : in std_logic; y0, y1, y2, y3 : out std_logic);
    end component termo_15_4;
    signal a0, a1, a2, a3, b0, b1, b2, b3, c1, c2, c3 : std_logic;
begin
    CA : termo_15_4 port map (x0 => x0, x1 => x1, x2 => x2, x3 => x3, x4 => x4, x5 => x5, x6 => x6, x7 => x7, x8 => x8, x9 => x9, x10 => x10, x11 => x11, x12 => x12, x13 => x13, x14 => x14, y0 => a0, y1 => a1, y2 => a2, y3 => a3);
    CB : termo_15_4 port map (x0 => x15, x1 => x16, x2 => x17, x3 => x18, x4 => x19, x5 => x20, x6 => x21, x7 => x22, x8 => x23, x9 => x24, x10 => x25, x11 => x26, x12 => x27, x13 => x28, x14 => x29, y0 => b0, y1 => b1, y2 => b2, y3 => b3);
    FA1 : full_adder port map (x => a0, y => b0, z => x30, s => y0, k => c1);
    FA2 : full_adder port map (x => a1, y => b1, z => c1, s => y1, k => c2);
    FA3 : full_adder port map (x => a2, y => b2, z => c2, s => y2, k => c3);
    FA4 : full_adder port map (x => a3, y => b3, z => c3, s => y3, k => y4);
end architecture structural;
