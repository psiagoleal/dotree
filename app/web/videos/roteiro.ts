// Caminho relativo: app/web/videos/roteiro.ts
// MT-48: the script of the feature videos, one scene per feature, in Portuguese. Each step
// is an action of the e2e suite with a caption; each scene ends in Playwright checks, so
// the script breaks if the app changes, instead of recording something else.
import { expect, type Page } from '@playwright/test';
import { formByMouse, point, r2ByMouse } from '../e2e/r2';
import { destacar, digitar, legenda, semLegenda, titulo } from './legenda';

export interface Cena {
	/** File name of the video, without extension: the order and the feature. */
	id: string;
	titulo: string;
	rodar: (page: Page, saida: string) => Promise<void>;
}

const mostrar = (page: Page) =>
	page.getByRole('dialog').getByRole('button', { name: 'Mostrar', exact: true });

/** Clicks "Montar a matriz" and discards the open exercise if the app asks. */
async function montar(page: Page) {
	await page.getByRole('button', { name: 'Montar a matriz' }).click();
	const descartar = page.getByRole('dialog').getByRole('button', { name: 'Descartar' });
	if (await descartar.isVisible({ timeout: 800 }).catch(() => false)) await descartar.click();
}

async function exemploR1(page: Page) {
	await page.getByRole('button', { name: 'Soma de produtos' }).click();
	await expect(page.getByTestId('level-current').locator('.dot')).toHaveCount(20);
}

/** Asks a help in two steps: the button, then "Mostrar" in the confirmation. */
async function pedir(page: Page, botao: string) {
	await page.getByRole('button', { name: botao, exact: true }).click();
	await page.waitForTimeout(600);
	await mostrar(page).click();
}

async function usarSolucao(page: Page, metodo: string) {
	await pedir(page, `Solução de ${metodo}`);
	await pedir(page, `Ver a solução de ${metodo} nível a nível`);
	await page.getByRole('button', { name: `Usar a solução de ${metodo}`, exact: true }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Substituir' }).click();
	await expect(page.getByTestId('complete')).toBeVisible();
}

/** Opens the costs panel, a <details>, unless it is open already. */
async function abrirCustos(page: Page) {
	const painel = page.getByTestId('costs');
	if ((await painel.getAttribute('open')) === null) await page.getByTestId('costs-summary').click();
}

const SETE = ['A', 'B', 'C', 'D', 'E', 'F', 'G'];

export const CENAS: Cena[] = [
	{
		id: '01-expressao-e-matriz',
		titulo: 'Expressão e matriz de pontos',
		async rodar(page) {
			await legenda(page, 'O dotree recebe uma expressão aritmética e monta a matriz de pontos.');
			await digitar(page.getByLabel('Expressão'), 'A+');
			await montar(page);
			await destacar(
				page.getByTestId('build-error'),
				'Um erro de sintaxe diz a coluna e o que se esperava.'
			);
			await digitar(page.getByLabel('Expressão'), 'A*B + C*D + 3(E+F) + G');
			await legenda(page, 'Cada variável recebe a sua largura em bits.', 2000);
			for (const [v, w] of Object.entries({ A: 3, B: 3, C: 2, D: 2, E: 2, F: 1, G: 1 })) {
				await page.locator(`input[name="width-${v}"]`).fill(String(w));
			}
			await montar(page);
			await destacar(
				page.getByTestId('level-current'),
				'Cada ponto é um bit de um produto parcial ou de uma variável, na coluna do seu peso.'
			);
			await destacar(
				page.getByTestId('term-legend'),
				'A legenda mostra de que termo vem cada ponto.'
			);
			await destacar(
				page.getByTestId('matrix-summary'),
				'Os produtos de bits viram portas AND: 20 pontos e 13 portas.'
			);
			await legenda(page, 'Antes de reduzir, o desafio: quantos bits tem a saída?', 2500);
			await page.getByLabel('Bits da saída').fill('7');
			await page.getByRole('button', { name: 'Responder' }).click();
			await destacar(
				page.getByTestId('width-result'),
				'A resposta revela W, e a matriz passa a mostrar todas as colunas da saída.'
			);
			await expect(page.getByTestId('width-result')).toHaveText('Acertou! A saída tem W = 7 bits.');
			await expect(page.getByTestId('matrix-summary')).toHaveText('20 pontos · 13 portas AND');
		}
	},
	{
		id: '02-perfil-de-alturas',
		titulo: 'Perfil de alturas',
		async rodar(page) {
			await legenda(
				page,
				'Em vez de uma expressão, pode-se dar só as alturas das colunas e o perfil de saída.'
			);
			await page.getByRole('button', { name: 'Perfil de alturas' }).click();
			await destacar(
				page.getByLabel('Expressão'),
				'{5,5; 1,1,1,1}: duas colunas de 5 pontos, e a saída com um ponto em cada uma de 4 colunas.'
			);
			await destacar(
				page.getByTestId('profile'),
				'O app mostra o que o perfil pede e onde a matriz ainda passa dele.'
			);
			await digitar(page.getByLabel('Expressão'), '{3; 1,1}');
			await montar(page);
			await legenda(page, 'Com {3; 1,1}, um FA na coluna 2^0 resolve.', 2200);
			await formByMouse(page, 0, ['a0', 'b0', 'c0']);
			await page.getByRole('button', { name: 'Concluir nível' }).click();
			await destacar(
				page.getByTestId('profile-reached'),
				'Perfil atingido, com a área e o atraso do circuito.'
			);
			await expect(page.getByTestId('profile-reached')).toHaveText(
				'Perfil atingido: área 1 A_FA, atraso 1 T_FA.'
			);
			await digitar(page.getByLabel('Expressão'), '{5; 2,1}');
			await montar(page);
			await legenda(page, 'Um perfil pode ser um bloco conhecido. A ajuda diz qual.', 2400);
			await pedir(page, 'Qual bloco é este?');
			await destacar(
				page.getByTestId('profile-block'),
				'É um compressor: o nome do bloco também é uma ajuda contada.'
			);
			await expect(page.getByTestId('profile-block')).toHaveText(/^É um compressor/);
		}
	},
	{
		id: '03-compressao',
		titulo: 'Compressão com FA, HA e contadores',
		async rodar(page) {
			await legenda(
				page,
				'A redução é feita à mão: selecione pontos de uma coluna e forme uma célula.'
			);
			await exemploR1(page);
			for (const s of ['a0_b1', 'a1_b0']) await point(page, 1, s).click();
			await page.getByRole('button', { name: 'Formar célula' }).click();
			await legenda(
				page,
				'Dois pontos formam um HA: soma na mesma coluna e vai-um na seguinte.',
				2600
			);
			await page.getByRole('button', { name: 'Desfazer' }).click();
			await legenda(page, 'Tudo se desfaz e refaz, também com Ctrl+Z e Ctrl+Y.', 2200);
			await semLegenda(page);
			await r2ByMouse(page);
			await destacar(
				page.getByTestId('metrics'),
				'Três níveis de FA e HA. As métricas contam células, área e atraso.'
			);
			await page.getByRole('button', { name: 'Fechar com CPA' }).click();
			await destacar(
				page.getByTestId('complete'),
				'Com duas linhas, o somador final (CPA) fecha o circuito.'
			);
			await expect(page.getByTestId('complete')).toBeVisible();

			await legenda(page, 'Além de FA e HA, há contadores de uma coluna: 7:3, 15:4 e 31:5.');
			await digitar(page.getByLabel('Expressão'), SETE.join(' + '));
			for (const v of SETE) await page.locator(`input[name="width-${v}"]`).fill('1');
			await montar(page);
			await legenda(page, 'Pelo teclado: Tab percorre os pontos, Espaço seleciona, F forma.', 2600);
			for (const v of SETE) {
				await point(page, 0, `${v.toLowerCase()}0`).focus();
				await page.keyboard.press('Space');
			}
			await page.keyboard.press('f');
			await destacar(
				page.getByTestId('metrics'),
				'Sete pontos viram um contador 7:3, com três bits de saída.'
			);
			await expect(page.getByTestId('metrics')).toContainText(/7:3\s*1/);
		}
	},
	{
		id: '04-ajudas-em-duas-etapas',
		titulo: 'Ajudas em duas etapas',
		async rodar(page) {
			await exemploR1(page);
			await legenda(page, 'Nenhuma ajuda aparece sem ser pedida, e cada uma pede confirmação.');
			await page.getByRole('button', { name: 'Dica', exact: true }).click();
			await legenda(page, 'Dá para desistir e tentar mais um pouco.', 2200);
			await mostrar(page).click();
			await destacar(page.getByTestId('hint'), 'A dica aponta o caminho sem dar a resposta.');
			await pedir(page, 'Próxima jogada');
			await destacar(page.getByTestId('next-move'), 'A próxima jogada mostra o passo do método.');
			await pedir(page, 'Limite inferior');
			await destacar(page.getByTestId('lower-bound'), 'Primeiro o número...');
			await pedir(page, 'Ver a conta do limite');
			await destacar(
				page.getByTestId('lower-bound-path'),
				'...depois o raciocínio: a segunda etapa.'
			);
			await legenda(page, 'Tudo o que foi pedido fica registrado e vai no arquivo do exercício.');
			await expect(page.getByTestId('lower-bound-path')).toContainText('20 − 7 = 13');
		}
	},
	{
		id: '05-solucoes-dadda-parhami-wallace-otimo',
		titulo: 'Dadda, Dadda (Parhami), Wallace e a solução ótima',
		async rodar(page) {
			await exemploR1(page);
			await legenda(page, 'Três métodos clássicos resolvem a mesma matriz.');
			await pedir(page, 'Solução de Dadda');
			await destacar(
				page.getByTestId('solution-summary'),
				'Dadda: reduz o mais tarde possível, até as alturas-alvo 2, 3, 4, 6, 9...'
			);
			await pedir(page, 'Solução de Dadda (Parhami)');
			await destacar(
				page.getByTestId('parhami-summary'),
				'Dadda (Parhami): a variante da fig. 8.14, com menos HA.'
			);
			await pedir(page, 'Solução de Wallace');
			await destacar(page.getByTestId('wallace-summary'), 'Wallace: reduz o quanto antes.');
			await pedir(page, 'Ver a solução de Wallace nível a nível');
			await destacar(page.getByTestId('wallace'), 'A segunda etapa mostra cada nível.');
			await page.getByRole('button', { name: 'Usar a solução de Wallace' }).click();
			await page.getByRole('dialog').getByRole('button', { name: 'Substituir' }).click();
			await destacar(
				page.getByTestId('metrics'),
				'Uma solução pode substituir o circuito, num passo que se desfaz.'
			);
			await destacar(
				page.getByTestId('comparison-table'),
				'A comparação põe lado a lado o seu circuito e as soluções pedidas.'
			);
			await expect(page.getByTestId('complete')).toBeVisible();

			await digitar(page.getByLabel('Expressão'), '{5,5; 1,1,1,1}');
			await montar(page);
			await legenda(page, 'Nos perfis de alturas, uma busca exata acha a solução ótima.');
			await pedir(page, 'Solução ótima');
			await destacar(
				page.getByTestId('optimal-summary'),
				'A solução ótima, com a sua área e o seu atraso.'
			);
			await expect(page.getByTestId('optimal-summary')).toContainText(
				'6 FA, 0 HA; área 6 A_FA; atraso 4 T_FA.'
			);
		}
	},
	{
		id: '06-custos-configuraveis',
		titulo: 'Custos configuráveis e medidos',
		async rodar(page) {
			await exemploR1(page);
			await usarSolucao(page, 'Dadda');
			await destacar(
				page.getByTestId('metrics'),
				'Por padrão, área e atraso em múltiplos do FA: A_FA e T_FA.'
			);
			await abrirCustos(page);
			await destacar(
				page.getByTestId('costs'),
				'Cada célula tem área e atraso próprios, em centésimos.'
			);
			await page.getByRole('textbox', { name: 'Atraso do FA', exact: true }).fill('0,8');
			await page.getByRole('button', { name: 'Aplicar custos' }).click();
			await destacar(
				page.getByTestId('metrics'),
				'Com um FA mais rápido, as métricas são recalculadas.'
			);
			await abrirCustos(page);
			await legenda(page, 'Há conjuntos medidos por síntese: ASIC sky130, FPGA com LUT6 e LUT4.');
			await page.getByRole('button', { name: 'ASIC sky130, rápido' }).click();
			await destacar(
				page.getByTestId('costs-origin'),
				'A origem de cada conjunto fica à vista, com o método.'
			);
			await abrirCustos(page);
			await page.getByRole('button', { name: 'Quartus, DE2' }).click();
			await destacar(
				page.getByTestId('metrics'),
				'E a placa DE2, medida no Quartus II 13.0: área em LE e atraso em ns.'
			);
			await expect(page.getByTestId('costs-badge')).toHaveText('medidos: Quartus, DE2');
			await expect(page.getByTestId('metrics')).toContainText(/LE/);
			await abrirCustos(page);
			await page.getByRole('combobox', { name: 'Unidades' }).selectOption('gatesNs');
			await legenda(
				page,
				'Os próprios valores podem ser dados em portas lógicas e ns, ou em LE e ns.'
			);
			await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
			await legenda(page, '"Restaurar o padrão" volta à rede de FA.', 2200);
			await expect(page.getByTestId('costs-summary')).toHaveText(
				'FA: área 1, atraso 1 · HA: área 0,5, atraso 0,5'
			);
		}
	},
	{
		id: '07-otimizador-e-comparacao',
		titulo: 'Otimizador e comparação',
		async rodar(page) {
			await exemploR1(page);
			await legenda(
				page,
				'O otimizador busca, num worker, os circuitos não dominados em área e atraso.'
			);
			const otimizador = page.getByRole('button', { name: 'Otimizador', exact: true });
			await expect(otimizador).toBeVisible({ timeout: 60_000 });
			await pedir(page, 'Otimizador');
			await destacar(
				page.getByTestId('optimizer-mode'),
				'Até 15,5 A_FA a busca é exata: nenhum circuito é melhor que estas opções.'
			);
			await destacar(
				page.getByTestId('optimizer-options'),
				'Duas opções: uma de menor área, outra de menor atraso.'
			);
			await page.getByRole('combobox', { name: 'Compressão preferida' }).selectOption('upTo73');
			await destacar(
				page.getByTestId('optimizer-preferred'),
				'Uma compressão preferida força o maior compressor primeiro, mesmo quando é pior.'
			);
			await destacar(
				page.getByTestId('comparison-table'),
				'Tudo entra na comparação, coluna a coluna.'
			);
			await pedir(page, 'Ver as opções do otimizador nível a nível');
			await page.getByRole('button', { name: 'Usar a opção 2' }).click();
			await page.getByRole('dialog').getByRole('button', { name: 'Substituir' }).click();
			await destacar(page.getByTestId('metrics'), 'A opção escolhida vira o circuito.');
			await expect(page.getByTestId('complete')).toBeVisible();
			await expect(page.getByTestId('comparison-table')).toContainText('Preferência: até o 7:3');
		}
	},
	{
		id: '08-diagrama-ligacoes-e-alturas',
		titulo: 'Diagrama, tabela de ligações e tabela de alturas',
		async rodar(page) {
			await exemploR1(page);
			await usarSolucao(page, 'Dadda');
			const diagrama = page.getByTestId('diagram');
			await destacar(
				diagrama,
				'Com o circuito completo, o diagrama de blocos mostra cada célula e o CPA.'
			);
			await page.getByRole('button', { name: 'Expandir portas AND' }).click();
			await destacar(diagrama, 'As portas AND dos produtos podem aparecer uma a uma.');
			await expect(diagrama.locator('g.gate')).toHaveCount(13);
			await destacar(
				page.getByTestId('wiring-table'),
				'A tabela de ligações diz de onde vem cada entrada de cada célula.'
			);
			const alturas = page.getByRole('heading', { name: 'Tabela de alturas', exact: true });
			await destacar(alturas.locator('..'), 'A tabela de alturas mostra as colunas nível a nível.');
			await legenda(page, 'Diagrama em SVG e tabelas em Markdown, prontos para o relatório.', 2600);
			const [svg] = await Promise.all([
				page.waitForEvent('download'),
				page.getByRole('button', { name: 'Baixar diagrama (SVG)' }).click()
			]);
			expect(svg.suggestedFilename()).toBe('dotree-diagrama.svg');
		}
	},
	{
		id: '09-verificacao',
		titulo: 'Verificação exaustiva',
		async rodar(page) {
			await exemploR1(page);
			await usarSolucao(page, 'Dadda');
			await legenda(page, 'O circuito é simulado contra a expressão, em todas as entradas.');
			await page.getByRole('button', { name: 'Verificar circuito' }).click();
			await destacar(
				page.getByTestId('verify-result'),
				'14 bits de entrada: 16.384 casos, todos certos.'
			);
			await expect(page.getByTestId('verify-result')).toHaveText(
				'16.384 casos, exaustivo, 0 erros.'
			);
			await legenda(page, 'Um multiplicador 12 × 12 tem 16,7 milhões de casos.');
			await digitar(page.getByLabel('Expressão'), 'AB');
			for (const v of ['A', 'B']) await page.locator(`input[name="width-${v}"]`).fill('12');
			await montar(page);
			await usarSolucao(page, 'Dadda');
			await page.getByRole('button', { name: 'Verificar circuito' }).click();
			await legenda(
				page,
				'A verificação roda num worker, com progresso, e a página continua respondendo.',
				3000
			);
			await expect(page.getByTestId('verify-result')).toHaveText(
				/16\.777\.216 casos, exaustivo, 0 erros\./,
				{
					timeout: 120_000
				}
			);
			await destacar(page.getByTestId('verify-result'), 'Todos os casos conferidos.');
		}
	},
	{
		id: '10-vhdl-e-placa-de2',
		titulo: 'VHDL e placa DE2',
		async rodar(page) {
			await exemploR1(page);
			await usarSolucao(page, 'Dadda');
			const vhdl = page.getByRole('heading', { name: 'VHDL', exact: true });
			await destacar(
				vhdl.locator('..'),
				'O circuito sai em VHDL: as células e o topo, com o nome de entidade escolhido.'
			);
			const topo = page.locator('details', {
				has: page.locator('pre[data-file="dotree_circuito.vhd"]')
			});
			await topo.locator('summary').click();
			await destacar(
				page.locator('pre[data-file="dotree_circuito.vhd"]'),
				'Cada célula do circuito é uma instância, com os mesmos nomes do diagrama.'
			);
			await expect(page.locator('pre[data-file="dotree_circuito.vhd"]')).toContainText('port map');
			await destacar(
				page.getByText(/^Inclui o topo para a placa DE2/),
				'Também o topo para a DE2: chaves SW na entrada, LEDs e displays HEX na saída, e o projeto do Quartus.'
			);
			await legenda(page, 'Tudo num .zip, pronto para o GHDL, o ModelSim ou o Quartus.', 2600);
			const [zip] = await Promise.all([
				page.waitForEvent('download'),
				page.getByRole('button', { name: 'Baixar todos (.zip)' }).click()
			]);
			expect(zip.suggestedFilename()).toMatch(/\.zip$/);
		}
	},
	{
		id: '11-exportar-e-abrir',
		titulo: 'Exportar e abrir um exercício',
		async rodar(page, saida) {
			await exemploR1(page);
			await formByMouse(page, 1, ['a0_b1', 'a1_b0', 'c0_d1']);
			await legenda(
				page,
				'O exercício fica salvo no navegador a cada passo, e pode ir para um arquivo.'
			);
			const baixando = page.waitForEvent('download');
			await page.getByRole('button', { name: 'Exportar exercício (.json)' }).click();
			const arquivo = `${saida}/dotree-exercicio.json`;
			await (await baixando).saveAs(arquivo);
			await page.evaluate(() => localStorage.clear());
			await page.reload();
			await legenda(
				page,
				'Em outra máquina, ou depois: "Abrir exercício" devolve o mesmo ponto.',
				3000
			);
			await page.getByTestId('file-input').setInputFiles(arquivo);
			await destacar(
				page.getByTestId('file-status'),
				'Expressão, células, ajudas e custos voltam como estavam.'
			);
			await expect(page.getByTestId('level-current').locator('.cell')).toHaveCount(1);
		}
	},
	{
		id: '12-como-usar',
		titulo: 'Como usar',
		async rodar(page) {
			await legenda(page, '"Como usar" abre a qualquer momento e não conta como ajuda.');
			await page.getByRole('button', { name: 'Como usar' }).click();
			const guia = page.getByRole('dialog', { name: 'Como usar o dotree' });
			for (const [secao, texto] of [
				['Passos', 'Os passos do exercício,'],
				['Teclado', 'os atalhos de teclado,'],
				['Ajudas', 'as ajudas,'],
				['Limitações', 'as limitações conhecidas'],
				['Referências', 'e as referências.']
			] as const) {
				const h = guia.getByRole('heading', { name: secao });
				await h.scrollIntoViewIfNeeded();
				await legenda(page, texto, 1800);
			}
			await page.keyboard.press('Escape');
			await expect(guia).toHaveCount(0);
		}
	},
	{
		id: '13-ingles-e-tema-escuro',
		titulo: 'Inglês e tema escuro',
		async rodar(page) {
			await exemploR1(page);
			await usarSolucao(page, 'Wallace');
			await legenda(page, 'A interface também está em inglês, e a escolha fica lembrada.');
			await page.getByRole('button', { name: 'English' }).click();
			await expect(page.getByText(/Build the dot diagram/)).toBeVisible();
			await legenda(page, 'O exercício salvo continua: é só retomá-lo.', 2200);
			await page.getByRole('button', { name: 'Resume' }).click();
			await destacar(
				page.getByTestId('metrics'),
				'Métricas, ajudas e circuito, tudo em inglês.',
				2600
			);
			await page.emulateMedia({ colorScheme: 'dark' });
			await destacar(
				page.getByTestId('diagram'),
				'O tema segue o do sistema: claro ou escuro.',
				3000
			);
			await page.getByRole('button', { name: 'Português' }).click();
			await page.getByRole('button', { name: 'Retomar' }).click();
			await expect(page.getByTestId('complete')).toBeVisible();
			await titulo(page, 'dotree\npsiagoleal.github.io/dotree\ngithub.com/psiagoleal/dotree', 3500);
			await page.emulateMedia({ colorScheme: 'light' });
		}
	}
];

/** Opens the app clean, with a title card. */
export async function abrir(page: Page, cena: Cena) {
	await page.goto('./');
	await page.evaluate(() => localStorage.clear());
	await page.emulateMedia({ colorScheme: 'light' });
	await page.reload();
	await expect(page.getByTestId('core-status')).toBeVisible();
	await titulo(page, cena.titulo);
}
