-- counter_7_3 - contador 7:3: y2 y1 y0 = numero de entradas x em 1
-- 4 full_adder, 3 em serie (ADR 0005 do dotree)
library ieee;
use ieee.std_logic_1164.all;
use work.all;

entity counter_7_3 is
    port (
        x0, x1, x2, x3, x4, x5, x6 : in  std_logic;
        y0, y1, y2                 : out std_logic
    );
end counter_7_3;

architecture structural of counter_7_3 is
    component full_adder is
        port (x, y, z : in std_logic; s, k : out std_logic);
    end component full_adder;
    signal s1, k1, s2, k2, k3 : std_logic;
begin
    FA1 : full_adder port map (x => x0, y => x1, z => x2, s => s1, k => k1);
    FA2 : full_adder port map (x => x3, y => x4, z => x5, s => s2, k => k2);
    FA3 : full_adder port map (x => s1, y => s2, z => x6, s => y0, k => k3);
    FA4 : full_adder port map (x => k1, y => k2, z => k3, s => y1, k => y2);
end architecture structural;
