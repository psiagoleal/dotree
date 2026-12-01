-- Caminho relativo: docs/estudos/contadores-por-tecnologia/vhdl/termo_7_3.vhd
-- termo_7_3: 7:3 sem FA. Conta 4 + 3 entradas em codigo termometro (aK = pelo menos K em 1)
-- e junta os dois: pelo menos K em 7 = OU de aI e bJ com I + J = K. y0 e a paridade.
library ieee;
use ieee.std_logic_1164.all;

entity termo_7_3 is
    port (
        x0, x1, x2, x3, x4, x5, x6 : in  std_logic;
        y0, y1, y2                 : out std_logic
    );
end termo_7_3;

architecture dataflow of termo_7_3 is
    signal p, q, o, a1, a2, a3, a4, b1, b2, b3, t2, t4, t6 : std_logic;
begin
    p  <= x0 and x1;
    q  <= x2 and x3;
    o  <= (x0 or x1) and (x2 or x3);
    a1 <= x0 or x1 or x2 or x3;
    a2 <= p or q or o;
    a3 <= (p and (x2 or x3)) or (q and (x0 or x1));
    a4 <= p and q;
    b1 <= x4 or x5 or x6;
    b2 <= (x4 and x5) or (x4 and x6) or (x5 and x6);
    b3 <= x4 and x5 and x6;
    t2 <= a2 or (a1 and b1) or b2;
    t4 <= a4 or (a3 and b1) or (a2 and b2) or (a1 and b3);
    t6 <= (a4 and b2) or (a3 and b3);
    y0 <= x0 xor x1 xor x2 xor x3 xor x4 xor x5 xor x6;
    y1 <= (t2 and not t4) or t6;
    y2 <= t4;
end architecture dataflow;
