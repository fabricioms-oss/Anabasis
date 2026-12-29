# Anabasis — instruções para cada sessão

Jogo de batalha histórica (época a definir) em três degraus de zoom, com realismo físico e psicológico acima de tudo, não arcade. Recomeça o Hoste do zero. O repositório `fabricioms-oss/hoste` é só referência: não alterar nada nele, não copiar por copiar.

Dono: Fabricio. Responder em português do Brasil, direto, sem introdução nem sugestão não pedida. Reconhecer erro sem rodeio.

## Regras de trabalho
- Perguntar antes de produzir qualquer coisa (código, página, teste grande): plano curto, esperar o "sim".
- Fazer só o que foi pedido. Economizar cota.
- Outras IAs mexem no código: `git fetch` e juntar antes de editar. Nunca forçar o push.
- Medir desempenho antes e depois. Dizer o que foi medido e o que é estimativa. Medida da nuvem (2 núcleos, sem placa de vídeo) só compara versões; a que vale é a do PC de meta.

## Economia de cota
- Uma sessão = um objetivo. Terminou: commit, push e para.
- Nunca ler arquivo grande inteiro: `grep -n` e ler só o trecho.
- Testes sem tela, uma linha por medição. Saída longa vai para arquivo, não para a conversa.
- Captura de tela só quando Fabricio apontar problema visual.
- Resposta final curta, sem recapitular.
- Ao fechar cada etapa, registrar abaixo o que foi medido, os limites, o próximo passo e como repetir.

## Princípios do jogo
- Existe uma batalha só. Os três níveis são formas de vê-la e comandá-la, e o que muda em um afeta os outros.
- A câmera não pode mudar quem vence: o cálculo leve deve dar, em média, o mesmo resultado do completo.
- Cada homem existe sempre, com a mesma identidade, posição, ferida e medo em qualquer zoom. A troca de detalhe não pode aparecer.
- Física manda, animação mostra. De perto, nada de animação pronta. De longe, poses prontas são aceitas, desde que mostrem o estado real da simulação.
- Corpos e armas ocupam espaço. Nada atravessa nada. A arma precisa de espaço livre e pode acertar amigo ou inimigo.
- Pressão, ondas, esmagamento, pânico e linhas cedendo nascem das interações individuais, nunca de efeito programado.
- Realismo histórico em armaduras, armas, proporções e comportamento.
- O tempo nunca para.

## Decisões
- Etapa 1: infantaria genérica configurável (a pé, lança e escudo), sem época. Combate leve entra na etapa 1.
- Medição no PC de meta com o .exe gerado pelo GitHub.
- Em aberto, decidir antes da etapa 2: como o salto de degrau convive com o atraso das ordens; o que o general vê de cima. Pergunta: o tempo pode acelerar?

## Etapas
Detalhe, contradições e riscos em `PLANO.md`.
1. Exército, 20 mil com pressão e pânico. 1a base (feita) · 1b.1 corpo e empurrão (feita) · 1b.2 quedas, sufocamento, velocidade × densidade (feita) · 1e desenho (feita, adiantada a pedido) · 1c mente e pânico (feita) · 1d combate leve (feita) · 1f bateria e medição (feita).
2. Ordens que viajam pelo campo.
3. Companhia e a troca de degrau.
4. Pessoal (referência: `proto3d/PLANO.md` do hoste).
5. Memória, trauma e o depois da batalha.

## Estrutura
- `ficha/` — o homem fora da batalha (corpo, traços, equipamento). Salva e carrega em JSON com versão de formato. Fonte única das medidas do corpo para os três degraus.
- `sim/` — batalha sem gráfico. Passo fixo de 30 Hz com 4 subpassos (120 Hz), semente, estado por grandeza (SoA), grade de vizinhos (`grade.rs`). Corpo de dois círculos com massa, giro, compressão em três trechos, amortecimento, atrito entre corpos e pernas de força limitada; números e fontes em `corpo.rs`. 1b.2: estado de cada homem (em pé ou caído; consciente, desmaiado ou morto; motivo), queda quando o empurrão passa do que pernas e passo seguram e não há apoio daquele lado, caído como corpo deitado que se pisa e em que se tropeça (grade própria), levantar, sufocamento por dose (pressão de frente e de trás no peito), andar respeitando o espaço à frente. 1c (`mente.rs`): cansaço pela curva de Rohmert, medo (pressão no peito, vizinhos fugindo, companheiros caídos à vista, inimigo perto, ser empurrado para trás, estar sozinho; amigos acalmam; coragem pesa), fuga acima de um limiar que sobe com a disciplina, freio perto do inimigo e cuidado perto de caídos; a ordem do cenário (até a etapa 2) fica separada da vontade. Percepção: vizinhos até 1,5 m, inimigo à frente até 3 m, resumo do campo em células de 5 m. Amigos nascem na formação e ficam na ficha (formato 2). Cada homem pensa 10 vezes por segundo, revezando pelo índice. 1d (`combate.rs`): guarda, estocada e recuperação; a mente escolhe o inimigo à mira e ao alcance da lança; a ponta acerta o primeiro corpo na linha (amigo ou inimigo; quem vê o amigo entrar segura o golpe na maioria das vezes); acerto por treino, escudo e direção do golpe; seis regiões; armadura; ferida por região no formato do degrau pessoal; sangramento até desmaio e morte (ATLS); cabeça desacorda ou mata; perna ferida derruba; braço ferido tira lança ou escudo; dor assusta, raiva abafa o medo; motivo da morte (sufocado, sangramento, golpe). Pulsos de luta (correção 1, `mente.rs`): cansado, com medo sem fugir ou com dor, o homem recua de frente para o inimigo até um metro além do alcance da lança, descansa e volta; quem está atrás de um companheiro que recua também recua (para de empurrar); só o recuo não desejado assusta. Perseguição (`mente.rs`): inimigo que foge não freia nem assusta, e ver o inimigo fugindo acalma; calmo e descansado, o homem corre atrás do inimigo em fuga a até 3 m, mais rápido quanto menor a disciplina; o golpe nas costas não tem escudo nem guarda. Envolvimento (`mente.rs`): sem inimigo firme a até 3 m e sem companheiro logo à frente na fila, quem vê os inimigos (15 m) a mais de 30° da ordem vai na direção deles; quem recua anda de costas, de frente para quem deixa, e pisa com cuidado se há caído atrás.
- `bancada/` — sem tela, uma linha por medição. Sem argumentos: determinismo + 20 mil com 1, 4 e todos os núcleos.
- `jogo/` — a batalha vista de cima, o mesmo código no Windows (`anabasis.exe`) e no navegador (WebGPU, sem paralelismo). `desenho.wgsl`: cada homem é um quadrado orientado desenhado por distância (ombros e cabeça em pé, corpo deitado caído; ponto cheio de longe). Roda: zoom; arrastar: mover; P: pressão no peito; M: medo; S: sangue perdido; R: recomeçar; sem pausa. Fugindo em amarelo, ferido puxado para o vermelho-escuro, recuando mais claro. Painel na página ou no título da janela.
- `web/index.html` — página que carrega o jogo no navegador.

Determinismo: cada homem calcula o próprio estado novo lendo só o passo anterior; vizinhos percorridos sempre na mesma ordem. Na simulação, nada de `ln`, `sin`, `exp` da biblioteca do sistema (diferem entre Windows e Linux): só + − × ÷ e raiz, ou o crate `libm`.

## Rodar
- Testes: `cargo test --release -p ficha -p sim`
- Bancada: `cargo run --release -p bancada -- --homens 20000 --passos 300 --nucleos 2`
- Coluna contra a parede: `cargo run --release -p bancada -- --coluna` (só mecânica, depois com queda e sufocamento por 60 s).
- Velocidade × densidade: `cargo run --release -p bancada -- --corredor` (comparada com Weidmann).
- Mente: `cargo run --release -p bancada -- --mente` (cena padrão com e sem mente por 60 s, contágio por disciplina, cansaço).
- Combate: `cargo run --release -p bancada -- --combate` (20 duelos, cena padrão por 120 s por lado, estocadas por fileira, motivos das mortes).
- Bateria: `cargo run --release -p bancada -- --bateria` (16 batalhas de até 240 s; cerca de 20 min na nuvem; rodar em segundo plano com a saída num arquivo).
- Debandada local: `cargo run --release -p bancada -- --setor` (100 × 30 contra 100 × 30, trecho de 20 filas azuis sem disciplina no meio; fração que já fugiu por distância ao trecho, 3 sementes, cerca de 2 min na nuvem).
- Envolvimento: `cargo run --release -p bancada -- --envolve` (fundo 50 × 40 contra largo 200 × 10, 2 sementes; frente, fundura e largura do bloco fundo e quantos do largo estão colados aos flancos ou atrás dele; cerca de 1 min).
- Escala: `cargo run --release -p bancada -- --escala` (5, 10, 20 e 30 mil; tempo de mente, corpo e combate; memória estimada).
- Ver no navegador: https://fabricioms-oss.github.io/Anabasis/ (publicado sozinho a cada push no main pelo `pages.yml`; precisa do GitHub Pages ligado em Settings > Pages > Source: GitHub Actions, que a sessão na nuvem não consegue ligar).
- Velocidade sem o Fabricio: o `windows.yml` roda a cada push e imprime a bancada (1 e 4 núcleos) no Windows do GitHub; ler com `gh run view ID -R fabricioms-oss/Anabasis --log | grep homens=`. Compara versões; não é o PC de meta. O .exe só é baixado pelo Fabricio no fim de cada etapa.
- Gerar os .exe à mão: aba Actions > windows > Run workflow (ou `gh workflow run windows.yml -R fabricioms-oss/Anabasis --ref main`). O GitHub compila no Windows com Rust 1.100.1 e roda os testes; os .exe ficam em Artifacts do run (zip, precisa estar logado). Releases só quando Fabricio criar a tag: a sessão na nuvem recebe 403 ao enviar tags.
- 1a: compilação no GitHub levou 3 min 12 s (primeira, sem cache); testes de determinismo passaram também no Windows.

PC de meta: i7-12700F (8 núcleos de desempenho + 4 de eficiência, 20 threads), 32 GB, AMD Radeon RX 7700 XT (Vulkan).

## Registro de medidas
- 1a, movimento provisório, 20 mil homens, 300 passos, semente 1415 (ms por passo, mediana / p95):
  - nuvem, 2 núcleos: 0,76 / 0,99. Só referência.
  - PC de meta: 1 núcleo 0,67 / 0,73; 4 núcleos 0,29 / 0,58; 20 núcleos 0,41 / 0,75. Com carga tão leve, 20 rende menos que 4 (custo de dividir o trabalho).
  - Impressão digital igual no Linux e no Windows (faddfc3137c7ea46): mesma semente, mesmo resultado nas duas máquinas.
- 1b.1, corpo e empurrão, mesma cena (os blocos se empurram nos últimos 2 s), nuvem (mesma sessão, antes → depois): 1 núcleo 0,76 → 6,18 ms; 2 núcleos 0,66 → 4,01 ms. Custo cerca de 6 a 8 vezes maior (4 subpassos, 4 pares de círculos por vizinho). PC de meta (mediana / p95): 1 núcleo 0,67 → 4,32 / 5,03 ms; 4 núcleos 0,29 → 1,45 / 1,74 ms; 20 núcleos 0,41 → 1,17 / 1,37 ms. Com 4 núcleos usa 4% dos 33 ms do passo. Impressão digital 49213625f41407fa igual no Linux e no Windows.
- 1b.1, coluna de 6 de largura contra a parede, esforço máximo, 15 s: a força chega inteira à frente em todas as profundidades (razão força na parede / soma das pernas entre 0,996 e 1,006). 1 fileira 473 N, 10 fileiras 4574 N, 50 fileiras 23212 N por fila. Tempo até 90%: 0,07 s (1), 0,80 s (10), 2,0 s (20), 7,0 s (50). Compressão máxima 3,6 cm (1) a 9,3 cm (50).
  - Conferência: Fruin (1993) relata 4,5 kN com 6 a 7 pessoas empurrando; aqui 10 fileiras dão 4,6 kN. Cada homem empurra cerca de 473 N, limitado pelo atrito do pé (0,6 × peso), mais perto de Kroemer (≥ 490 N com pés apoiados) do que do pânico de Fruin (cerca de 690 N por pessoa).
  - Limites: com 20 e 50 fileiras o homem da frente aguenta 9 a 23 kN, muito acima do que mata (6,2 kN por 15 s); falta ele cair ou sufocar (1b.2). Paredes sem atrito. Com 10 a 50 fileiras a coluna ainda se acomoda devagar aos 15 s (até 0,08 m/s). Esforço e velocidade desejada são fixos por cenário até a 1c. Rigidez depois de 4 cm, amortecimento, atrito entre corpos e giro são estimativas.
- 1b.2, queda, caído, sufocamento e andar em multidão. Nuvem, mesma cena, antes → depois (as repetições variam até 30%): 1 núcleo 6,45 → 9,45 ms (p95 9,52 → 15,11); 2 núcleos 4,34 → 7,47 ms (p95 6,11 → 11,97). O trecho mais caro é logo depois do choque, com os caídos. PC de meta, 1b.1 → 1b.2 (mediana / p95): 1 núcleo 4,32 / 5,03 → 7,75 / 13,63 ms; 4 núcleos 1,45 / 1,74 → 2,16 / 3,96 ms; 20 núcleos 1,17 / 1,37 → 1,59 / 2,16 ms. Com 4 núcleos o pior passo usa 12% dos 33 ms. Impressão digital 5714c915c1b52faf e os mesmos 1680 caídos no Linux e no Windows.
  - Cena padrão: blocos que andam a 1,3 m/s um contra o outro sem frear derrubam 1680 de 20 mil (8%) nos 2 s de contato. Ninguém desmaia nem morre em 10 s. A mente (1c) precisa frear e firmar o corpo antes do choque.
  - Coluna viva contra a parede, 60 s, esforço máximo (desmaiados + mortos): 1 fileira 0 de 6; 2, 0 de 12; 5, 0 de 30; 10, 36 de 60 (primeiro desmaio aos 14,3 s); 20, 94 de 120 (5,0 s); 50, 268 de 300 (4,0 s). Os da frente morrem em pé, presos entre a parede e os de trás, como nos relatos de esmagamento.
  - Corredor periódico 4 × 20 m, só andando (velocidade sim / Weidmann, m/s): densidade 0,5: 1,34 / 1,30; 1,0: 1,14 / 1,06; 1,5: 0,81 / 0,81; 2,0: 0,62 / 0,60; 3,0: 0,32 / 0,34; 4,0: 0,14 / 0,16; 5,0: 0,00 / 0,04. Regra individual: quem anda mantém 0,5 s até o da frente, com 0,43 m de distância mínima (Johansson); quem empurra, não.
  - Limites: na largada parada, o tranco derruba para trás parte da última fileira da coluna (2 de 12 com 2 fileiras, 7 de 30 com 5). A rigidez inicial (7 N/mm, medida no esterno) deve ser mole demais para corpo, escudo e braços contra outro corpo; revisar. Caídos não são arrastados nem empurrados e não somam peso uns sobre os outros. Falta a queda de quem empurra e perde o apoio da frente. Ângulos de queda, tolerância, apoio, tropeço, levantar, desmaio e recuperação são estimativas.
- 1e, desenho, no navegador do PC de meta (WebGPU, simulação num núcleo, sem paralelismo): aos 18,6 s, com 6938 caídos, passo de 24,6 ms (74% dos 33 ms) e desenho de 0,2 ms; o tempo do jogo ainda acompanha o real (18,6 s contra 18,8 s). No Windows do GitHub (bancada a cada push): 1 núcleo 5,63 / 11,22 ms; 4 núcleos 3,06 / 4,96 ms. A simulação não mudou (impressão digital 5714c915c1b52faf).
  - Visto na tela: sem freio nem desvio, quem vem atrás tropeça nos caídos e cai em fila, como dominó; aos 18,6 s são cerca de 6900 caídos (35%), iguais nos dois lados (3440 azuis, 3474 vermelhos aqui). É falta de vontade, não de física: a 1c precisa fazer o homem frear, firmar o corpo e desviar ou pisar com cuidado.
  - Limites: no navegador a simulação roda num núcleo; com mais caídos ou mais homens passa dos 33 ms e o tempo do jogo atrasa. Silhuetas provisórias, sem escudo nem lança.
- 1c, mente e pânico. Nuvem, mesma cena, antes → depois (repetições variam até 30%): 1 núcleo 11,24 → 15,88 ms (p95 20,75 → 18,99); 2 núcleos 7,97 → 10,39 ms (p95 14,84 → 16,53). Cerca de 30 a 40% mais cara na mediana; o pico caiu porque quase ninguém cai. Windows do GitHub, 1e → 1c (mediana / p95): 1 núcleo 5,63 / 11,22 → 14,29 / 17,35 ms; 4 núcleos 3,06 / 4,96 → 8,11 / 10,98 ms, cerca de 2,5 vezes mais caro. No navegador (um núcleo, 24,6 ms antes) deve passar dos 33 ms perto do choque: estimativa, falta medir.
  - Cena padrão, caídos sem mente → com mente: 10 s 1689 → 0; 20 s 7765 → 181; 60 s 18845 → 1372. Com mente, aos 60 s: 307 desmaiados e 186 mortos por sufocamento na linha de choque, 556 fugindo, medo médio 0,15, cansaço médio 0,11.
  - Contágio (bloco parado de 600, 24 começam em pânico num canto, 20 s): disciplina 0,1 → 92 fugiram; 0,5 → 33; 0,9 → 26.
  - Cansaço (um homem empurrando a parede com tudo): 433 N no primeiro segundo, metade aos 5 s, 147 N (30%) a partir dos 6 s. Rohmert dá cerca de 6 s a 100% da força.
  - Coluna viva com cansaço (desmaiados + mortos em 60 s): 10 fileiras 36 → 0; 20, 94 → 50; 50, 268 → 227. Quem cansa empurra menos.
  - Limites: os pesos do medo, o limiar de fuga, as distâncias de freio e cuidado, a perda de força e a recuperação são estimativas (o contágio foi ajustado por este teste). A curva de Rohmert é geral, não das pernas. O contágio ainda se espalha pouco (no máximo 92 de 600). O cansaço pode estar tirando força demais do esmagamento: falta o peso do corpo inclinado de quem não empurra com as pernas. Dor e raiva esperam a ferida (1d); confiança no capitão espera os comandantes (etapa 2).
- 1d.0, custo da mente: cada homem passa a pensar a cada 3 passos (10 Hz). Nuvem, 1 núcleo, mente ligada, antes → depois: aproximação 15,85 → 13,90 ms; choque 18,14 → 15,28 ms (mente custava cerca de 4,4 ms por passo; passou a cerca de 1,7 ms). O contágio ficou fraco com a mudança e foi reajustado (peso do contágio de perto 2,0 → 3,0): bloco de 600, 24 em pânico, 20 s: disciplina 0,1 → 264 fugiram; 0,5 → 56; 0,9 → 35. Com 4,0 até os disciplinados debandavam (81).
- 1d, combate leve. Nuvem, cena padrão de 10 s: 1 núcleo 14,95 ms (p95 37,14, com ruído); 2 núcleos 9,90 ms (p95 13,85). Windows do GitHub, 1c → 1d (mediana / p95): 1 núcleo 14,29 / 17,35 → 13,48 / 19,06 ms; 4 núcleos 8,11 / 10,98 → 7,32 / 9,99 ms. O corte da mente pagou o combate.
  - Duelo, 20 sementes, 60 s: 19 com ferida; primeira ferida em 6,0 s (mediana); ninguém morre em 60 s; os dois seguem de pé em 7.
  - Cena padrão, 120 s: azul 6285 de pé, 437 mortos, 874 fugindo; vermelho 7115 de pé, 431 mortos, 1005 fugindo. 129 feridas em companheiros. Mortos por motivo: sufocado 655, sangramento 127, golpe 86. Nenhum lado quebra em 120 s.
  - Estocadas por homem, pela fileira inicial: frente 5,3; 2ª 3,6; 3ª 3,3; 4ª 3,1; 5ª 2,9; 6ª 2,6; 7ª 2,3; da 8ª para trás 0,6. Os de trás só lutam quando os da frente caem, fogem ou as linhas se misturam.
  - Limites: tabelas de acerto, regiões, armadura, gravidade, sangramento, alcance (0,7 × lança + 0,4 m) e tempos da estocada são estimativas. Desmaio aos 40% e morte aos 50% de sangue perdido são estimativas a partir das classes do ATLS. O escudo é só um fator de defesa, não um corpo; a estocada não empurra; lança não quebra. Morto preso na multidão fica de pé até perder o apoio. O sufocamento domina as mortes porque os blocos de 50 fileiras empurram sem parar e ninguém debanda; falta conferir com fontes onde morriam os homens nas batalhas antigas (1f).
- 1f, bateria (6 mil homens por batalha; um lado quebra quando os firmes, em pé, conscientes e sem fugir, caem abaixo de 40%; roda até a quebra mais 30 s ou 240 s). Régua das fontes: Krentz (1985), cerca de 5% de mortos no vencedor e até 14–15% no vencido nas batalhas de hoplitas; Sabin (2000), corpo a corpo de horas com poucas baixas (5% ou menos) até um lado quebrar, quando começa a matança; lutas em pulsos, com pausas em que as linhas se afastam.
  - Neutro, 100 × 30 contra 100 × 30, 8 sementes: 2 quebras (uma de cada lado, aos 65 e 67 s); nas outras 6 ninguém quebra em 240 s. Mortos de 1,8% a 4,3% por lado; o vencido perde pouco mais que o vencedor (3,5% contra 2,5%). Sufocamento é cerca de metade das mortes; metade dos mortos já tinha fugido.
  - Profundidade, 100 × 40 (4 mil) contra 100 × 10 (mil), 4 sementes: o fundo vence 3 (quebra aos 82–93 s); na quarta o raso termina com 44% de firmes. O fundo perde cerca de 1%; o raso, de 5% a 8%, quase todos por sangramento e golpe.
  - Mesmo número, 50 × 40 contra 200 × 10 (2 mil cada), 4 sementes: ninguém quebra; o largo perde 1,5% a 2,5% e o fundo cerca de 1%. O largo não envolve o fundo pelos lados.
  - Pânico: nos lados que quebraram, os 50 primeiros a fugir estavam espalhados por toda a frente (desvio de 14 a 34 m numa frente de 89 m, perto do que daria ao acaso), e a fração fugindo quase não muda na quebra (0,20 → 0,22 → 0,22). A quebra vem do desgaste (caídos, feridos, cansados), não de uma debandada que nasce num ponto e se espalha.
  - Escala, nuvem, 2 núcleos (ms por passo, mediana / p95; ms médio de mente / corpo / combate; memória estimada): 5 mil 3,65 / 5,25 (0,56 / 2,73 / 0,29; 2,9 MB); 10 mil 7,24 / 10,65 (1,07 / 5,82 / 0,56; 5,7 MB); 20 mil 13,94 / 17,58 (1,89 / 10,75 / 0,93; 11,4 MB); 30 mil 21,11 / 27,17 (2,92 / 17,19 / 1,36; 17,1 MB). Cresce em linha reta; o corpo é cerca de 77% do passo. Impressão digital da cena padrão sem mudança (3c11789544a1631a).
  - PC de meta, fim da etapa 1 (mediana / p95): 20 mil com 1 núcleo 8,92 / 12,69 ms; 4 núcleos 3,23 / 4,47 ms; 20 núcleos 2,83 / 3,30 ms. Escala com 20 núcleos: 5 mil 1,17 / 1,49 (mente 0,23, corpo 0,79, combate 0,18); 10 mil 1,79 / 2,19; 30 mil 3,94 / 4,65 (0,80 / 2,58 / 0,60). 30 mil usam 14% dos 33 ms do passo; 20 mil com 4 núcleos, 10%. Impressão digital igual à da nuvem. Falta: quadros por segundo do `anabasis.exe` perto do choque.
  - Correções propostas (esperam aprovação): (1) pulsos de luta: quem está cansado ou com medo, sem chegar a fugir, recua para fora do alcance e volta depois, em vez de ficar colado; deve baixar o esmagamento e alongar a luta; (2) debandada local: o contágio a meia distância e a perda de amigos ainda não fazem o pânico nascer num trecho e correr pela linha; (3) perseguição: quem vence não persegue nem ataca as costas de quem foge, por isso o vencido morre pouco; (4) envolvimento: a linha mais larga não vira para atacar pelos lados; (5) custo: o corpo pode pular subpassos para quem não está em contato.
- Correção 1, pulsos de luta. Fonte: nos pulsos, os homens saem um ou dois passos do alcance da arma sem perder o contato; o lado mais confiante avança e o outro sai; macro-pausas de formações inteiras eram raras (Sabin; Goldsworthy; acoup.blog, "Battle Pulses", 2025).
  - Bateria, antes → depois. Neutro (8 sementes, 240 s): quebras 2 → 1 (a única aos 172 s); mortos por lado 1,8–4,3% → 2,9–5,2%; parte do sufocamento nas mortes cerca de 53% → 33% (o resto é golpe e sangramento). Profundidade (4 sementes): o fundo vence 3 → 4, e a quebra vem mais tarde (82–93 s → 164–240 s). Mesmo número: sem mudança (ninguém quebra).
  - Cena padrão de 20 mil, 240 s: cada homem das duas primeiras fileiras entra e sai do recuo cerca de uma vez por minuto; metade da frente recuada a qualquer momento; estocadas por 20 s sobem de 1362 para 3879 e caem para 2530 no fim. Mortos aos 240 s: 530 (sufocado 220, sangramento 167, golpe 143).
  - Custo, nuvem: 1 núcleo 14,40 → 15,39 ms; 2 núcleos 10,53 → 10,30 ms (dentro do ruído).
  - Limites: quem para em cima de um caído não sai de cima, e o caído não levanta; na cena de 20 mil os caídos sobem até 36% aos 240 s, quase todos na fuga do fim. Os limiares de recuo e volta são estimativas. A debandada continua espalhada pela frente (item 2 da lista, debandada local).
- Perseguição (item 3 da lista). Fonte: em Mantineia, os espartanos lutam longa e teimosamente até pôr o inimigo em fuga, depois perseguem pouco tempo e pouca distância; parte dos vencidos morre pisoteada ao tentar escapar antes de ser cercada (Tucídides 5.72–5.73).
  - Bateria, pulsos → pulsos e perseguição. Neutro (8 sementes): quebras 1 → 5 (aos 184–240 s); mortos do vencido 3,1–4,7%, do vencedor 2,7–4,0% (sem a quebra aos 240 s, que não deixa tempo de perseguir). Profundidade: o fundo vence as 4, mais cedo (164–240 s → 162–200 s); o raso perde 8,4–10,8% (antes 6,3–10,2%), e os mortos que tinham fugido sobem de 9–18 para 19–32. Mesmo número: ninguém quebra; mortos depois de fugir sobem de 3–14 para 10–16 no largo.
  - Custo, nuvem, cena padrão de 10 s (ainda ninguém foge; impressão digital igual, 522221300fe35931): 1 núcleo 12,30 ms, 2 núcleos 7,14 ms (antes 15,39 e 10,30; diferença é ruído da nuvem).
  - Limites: a bateria para 30 s depois da quebra ou aos 240 s, então mede só o começo da perseguição; o vencido ainda perde menos que os 14–15% de Krentz. Quem persegue pisa com cuidado perto de caídos, e a faixa de corpos na linha de choque segura a perseguição. Quem foge e quem persegue correm na mesma velocidade; só morre quem fica preso na multidão, ferido ou caído. Ninguém larga o escudo para correr. Não há cavalaria nem tropa leve, que faziam a maior parte da matança na fuga. O alívio pela vitória e a velocidade por disciplina são estimativas.
- Debandada local (item 2 da lista). Fonte: com medo, cada homem cobre o lado sem escudo com o escudo do vizinho da direita, e os outros seguem o da ponta pelo mesmo medo (Tucídides 5.71); em Mantineia o vencedor entra pelo buraco que não foi fechado (5.72).
  - Teste do trecho fraco (20 filas azuis com disciplina 0,05 e coragem 0,2 no meio da linha), fração dos azuis que já fugiram aos 30 / 60 / 90 / 120 s, 3 sementes: trecho fraco 0,92–0,95 já aos 30 s; até 9 m dele 0,12–0,17 / 0,36–0,52 / 0,74–0,78 / 0,82–0,94; de 9 a 18 m 0 / 0,04–0,06 / 0,32–0,52 / 0,52–0,85; além de 18 m 0 / 0 / 0,02–0,05 / 0,08–0,49. O pânico já nasce num trecho e corre pela linha, cerca de 9 m a cada 30 s, sem mudar nada na mente.
  - A medida da bateria (os 50 primeiros a fugir espalhados pela frente) enganava: com tropa igual em toda a frente não há trecho fraco, e os primeiros a fugir nascem em qualquer lugar.
  - Tentativas desfeitas: (a) medo de lado aberto e de inimigo do lado ou atrás: no choque as linhas se misturam e isso aparece em toda a frente; tudo quebra em 26–101 s quase sem mortos e o lado fundo perde 2 de 4 para o raso. (b) Medo pelos amigos que fogem (0,3 cada) ou caem (0,2 cada): no trecho fraco a linha inteira cai em 90–120 s; na bateria neutra as 8 quebram em 89–155 s (antes 5, em 184–240 s) e os mortos caem para 0,7–2,5% por lado, mais longe de Krentz. Os laços aceleram o que já existe e pioram a bateria.
  - Simulação sem mudança (impressão digital 522221300fe35931); só entrou o teste.
  - Limites: falta ver o vizinho fugir a meia distância (Mantineia: a ala que vencia fugiu ao ver o centro derrotado); a velocidade do pânico pela linha não tem fonte para comparar.
- Envolvimento (item 4 da lista). Fonte: as alas passam da linha inimiga, e a que sobra começa a cercar (Tucídides 5.71–5.73, Mantineia).
  - Regra: sem inimigo firme a até 3 m e sem companheiro logo à frente na fila, quem vê os inimigos a mais de 30° da ordem vai na direção deles. Na frente reta nada muda; os de trás seguem a fila.
  - Bateria, perseguição → envolvimento. Neutro: quebras 5 → 7 de 8 (150–207 s); vencido 4,5–5,4% de mortos, vencedor 2,4–3,9% (antes 3,1–4,7% e 2,7–4,0%); sufocamento cai de cerca de 30–45% para 10–25% das mortes. Profundidade: o fundo vence as 4, um pouco mais cedo (125–180 s); o raso perde 8,5–9,3%. Mesmo número: ninguém quebra em 240 s, mas o fundo termina com 66–76% de firmes (antes 78–89%) e perde 28–37 (antes 19–31).
  - `--envolve`: aos 30 s, 48–51 do largo colados aos flancos do fundo (antes 31–37); aos 120 s, 74–108 atrás dele (antes 38–46). O fundo ainda atravessa a linha fina pelo meio (frente de 10 m para 74–91 m em 90 s) e se alonga.
  - Teste do trecho fraco: sem mudança de forma (até 9 m: 0,76–0,92 aos 120 s).
  - Custo, nuvem, cena padrão (impressão digital 2200c386f0250e68): 1 núcleo 12,36 ms, 2 núcleos 7,84 ms (antes 12,44 e 7,68).
  - Tentativas desfeitas: (a) quem tem o inimigo mais perto do lado ou atrás vira para ele: no aperto, quem vira é esmagado pelo peito e o sufocamento volta a metade das mortes; nenhuma das 8 neutras quebra. Só para quem tem menos de 300 N no peito: pior ainda (105–191 sufocados por lado). (b) Ir na direção dos inimigos vistos em qualquer ângulo: a frente reta do fundo se desmancha seguindo o centro dos inimigos e o raso vence 1 ou 2 de 4.
  - Limites: a vista de 15 m é curta; quem passa longe da ponta inimiga não a vê e segue reto pelo campo vazio. Ninguém vira para enfrentar quem ataca do lado. Sem ordem de girar a ala (etapa 2).
- Caídos. Cena padrão de 20 mil, 240 s, caídos aos 60 / 120 / 180 / 240 s: 798 / 3783 / 7071 / 9901 (50% no fim; 88% acordados no chão).
  - Causa principal: quem recuava andava de costas a 0,8 m/s sem olhar os caídos atrás e tropeçava (acima de 0,5 m/s). Agora, de costas, pisa com cuidado (0,4 m/s) se há caído atrás: 622 / 1606 / 4379 / 7310.
  - Quem está no chão aos 120 s: 1003 de 1606 com a perna inutilizada por golpe (cai e não levanta, pela regra da 1d); aos 240 s, 4479 de 7310 já tinham fugido e caíram na fuga.
  - Tentativa desfeita: quem pisa num caído dá passos para sair de cima (0,5 m/s): na multidão os passos de lado derrubam mais (10468 aos 240 s).
  - Bateria, envolvimento → recuo cuidadoso. Neutro: quebras 7 → 4 de 8 (167–201 s); vencido 4,7–7,1%, vencedor 2,5–4,9%; sufocamento 10–20% das mortes. Profundidade: o fundo vence as 4 (147–198 s); o raso perde 10,2–12,2% (antes 8,5–9,3%), mais perto de Krentz. Mesmo número: o largo vence 1 de 4 (222 s).
  - Custo, nuvem: impressão digital dos primeiros 10 s igual (2200c386f0250e68); a diferença de tempo foi ruído.
  - Limites: quem tem a perna inutilizada não se arrasta nem é ajudado; caídos não levantam enquanto alguém pisa em qualquer parte do corpo.
- Custo do corpo (item 5), avaliado e não feito: pular subpassos de quem não está encostado rende pouco, porque quem anda em formação precisa dos vizinhos a cada subpasso para manter 0,5 s até o da frente, e na formação de 0,9 m quase ninguém fica longe o bastante (seria preciso mais de 1 a 2 m de folga). Baixar de 4 para 3 subpassos mudaria toda a física medida.
- Próximo: vista longa para o envolvimento (quem não vê inimigo a 15 m olha até cerca de 75 m).

## Commits
Terminar a mensagem de commit com:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
