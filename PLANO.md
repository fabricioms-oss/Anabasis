# Anabasis — plano

## Visão (do autor)
Três degraus de zoom, com zoom contínuo dentro de cada um. Em cada degrau o jogador é alguém:
1. **Exército**: o general ou, se ele morrer, o maior posto vivo, depois que a notícia corre. Meta de 20 a 30 mil homens, desenhados como figurinhas planas geradas do modelo 3D, quase ao custo de um pixel, mas com forma. Cada um tem corpo com massa, que empurra, e mente própria.
2. **Companhia**: o capitão, com voz sobre dezenas ou centenas de homens. Corpos leves em 3D, com armas e colisão.
3. **Pessoal**: controla um soldado com mouse e teclado, ou só sussurra e ele decide se segue. Também pode só assistir. Meta de 30 a 50 homens com corpo físico completo. Muito gore, íntimo, impactante.

**Ordens** têm atraso e podem falhar: trombeta (longe, ordens simples), bandeira (precisa ser vista), mensageiro (detalhado, lento, pode morrer) e voz (raio curto, repassada de homem a homem). Barulho, elmo e pânico atrapalham. Enquanto o jogador está num degrau, os outros comandantes seguem a última ordem conforme o temperamento.

**Mente**: medo, cansaço, dor, disciplina, raiva, coragem, laços e confiança. O soldado lembra do que viveu e confia mais ou menos no general e no capitão. A experiência fortalece e também traumatiza.

**Fim da batalha**: nasce da multidão, quando um lado quebra. Sem barra de vitória. Perseguição sem ordem, saque, reservas, prisioneiros e resgate. O depois é jogável: feridos chamando, homens procurando amigos, o jogador decidindo quem socorrer.

**Futuro**: soldados passam de uma batalha para outra. A ficha de cada homem nasce separada da batalha e pode ser salva.

## Contradições em aberto (decidir antes da etapa 2)
1. **Salto de degrau contra atraso das ordens.** Dar a ordem como general e saltar para o capitão que vai recebê-la permite cumpri-la antes do mensageiro chegar. Precisa de regra (ex.: ao saltar, só agir sobre o que aquele homem sabe). **Decidido (29/12/2026):** o jogador é sempre uma pessoa no campo; ao descer, vira aquele capitão e manda por voz só na companhia dele. Fica aceito, como concessão, que ele leva consigo o plano do general: pode estar em um lugar só, e as outras companhias continuam esperando o mensageiro.
2. **O que o general vê.** A câmera de exército mostra o estado real de 30 mil homens na hora, informação que o general não teria; isso esvazia mensageiros e bandeiras. Limitar ao que ele e os relatos alcançam, ou aceitar como concessão. **Decidido:** vê tudo, ao vivo, no zoom máximo. O realismo do comando fica no atraso, na perda e no erro das ordens.
3. **Leve igual ao completo, em média.** Não há com que comparar na etapa 1 (o completo só chega na 4), e com 20 mil não dá para rodar o completo. Saída: calibrar os dois contra dados reais e, na etapa 4, comparar os dois em batalhas pequenas. No hoste essa comparação (item 15 do `proto3d/PLANO.md`) nunca foi feita.
4. **Figurinhas "geradas do modelo 3D" antes do modelo existir.** Na etapa 1 são provisórias. As medidas do corpo ficam fixadas já na `ficha`, fonte única para os três degraus.
5. **"O tempo nunca para" vale para acelerar?** Batalhas reais duravam horas. Pergunta ao autor. **Decidido:** acelera até 4×, nunca pausa; no navegador, só 1×.

## Riscos (do mais grave ao menos grave)
1. **Pressão que não chega à frente.** Problema aberto do hoste em Azincourt. Causas prováveis: a força anda um homem por iteração do cálculo (o hoste usa passo de 1/15 s), e as fileiras de trás param no lugar da formação em vez de empurrar. Resposta: massa e rigidez reais, passos internos curtos, fileiras de trás empurrando por urgência individual. Primeiro teste da 1b.
2. **Resultado mudar com a máquina.** Regra do determinismo no `CLAUDE.md`. Já conferido na 1a: mesma impressão digital no Linux e no Windows, com 1, 2 e 8 núcleos.
3. **Medir só vale no PC de meta.** A nuvem tem 2 núcleos e nenhuma placa de vídeo.
4. **Os degraus rodam juntos.** No degrau 3, os 20 mil continuam no modelo leve, mais a companhia e os corpos completos. A etapa 1 não pode usar a CPU inteira.
5. **Fronteira entre modelos.** Homem completo empurrando e golpeando homem leve. O estado leve guarda desde já a ação (guarda, golpe, recuperação, caído, rastejando), a ferida por região do corpo e o rumo, para o corpo completo retomar sem salto.
6. **Mente de 30 mil.** Percepção (quem vê quem) costuma pesar. Limitar a vizinhos próximos e a um campo de som numa grade.
7. **Combinações crescem rápido.** Figurinhas (poses × direções × equipamento × feridas) e calibração (arma × armadura × treino). Manter poucas épocas até a etapa 4.

## Etapa 1 — Exército: 20 mil com pressão e pânico
Uma sessão por item. Decisões: infantaria genérica configurável (a pé, lança e escudo), sem época; combate leve entra.

**Meta proposta** (estimativa até medir): 20 mil em tempo real usando até 4 dos 8 núcleos de desempenho do PC de meta; desenho a 60 quadros por segundo no p95.

- **1a. Base** — feita. Ver `CLAUDE.md`.
- **1b. Corpo e empurrão.** Dividida em 1b.1 (corpo, contato, pernas, vontade, pressão, coluna; feita, ver `CLAUDE.md`) e 1b.2 (quedas, caídos como obstáculo, sufocamento, velocidade × densidade; feita, ver `CLAUDE.md`). Cada homem como dois círculos (ombros mais largos que o peito), massa do corpo mais equipamento, aceleração limitada pela perna, atrito, queda quando a força passa do equilíbrio, caído vira obstáculo, sufocamento sob pressão prolongada. Fileiras de trás empurram por urgência individual. Testes:
  - coluna de 50 fileiras contra uma parede: a força chega à frente? Em quanto tempo?
  - velocidade × densidade comparada com medições de multidões reais (Weidmann; Fruin; Helbing, turbulência de multidão). Números a conferir nas fontes, mais de uma fonte por medida.
  - densidade máxima e esmagamento.
- **1c. Mente e pânico** (feita, ver `CLAUDE.md`). Medo, cansaço, dor, disciplina, coragem, laços com vizinhos e confiança (traços estáveis na `ficha`, estado do momento na `sim`). Percepção local: vizinho caindo ou fugindo, inimigo no flanco, grito. Fugir é decisão de cada um. Teste: a fuga começa num ponto e se espalha sem regra geral; com disciplina alta, se espalha menos.
- **1d. Combate leve** (feita, ver `CLAUDE.md`). A arma precisa de setor livre e pode acertar amigo. Ferida por região do corpo, no mesmo formato que o degrau 3 vai usar. Tabela arma × armadura provisória, marcada como estimativa até a etapa 4. Ação de cada homem guardada (risco 5).
- **1e. Desenho** (feita antes da 1c e da 1d, a pedido do Fabricio, para ver o que existe; também no navegador). 30 mil silhuetas planas provisórias, zoom contínuo, cor por lado, camadas de diagnóstico (pressão e medo). Passo da simulação independente do quadro. Primeira versão para assistir; sem ordens do jogador.
- **1f. Bateria e medição** (feita, ver `CLAUDE.md`; correções propostas lá).
  - exércitos iguais ≈ 50/50 em várias sementes;
  - coluna funda contra rasa, e o inverso (sem profundidade o resultado tem que mudar);
  - pânico emergente;
  - determinismo;
  - bancada com 5, 10, 20 e 30 mil: ms por passo (mediana e p95) por sistema, memória; quadros por segundo p95 no jogo. Rodado pelo Fabricio no PC de meta.

## Etapas seguintes
2. Ordens que viajam pelo campo (trombeta, bandeira, mensageiro, voz).
   - **2a. Cadeia de comando** (feita, ver `CLAUDE.md`): companhias de 10 filas com capitão (frente, ponta direita) e segundo (última fileira, ponta esquerda, como o optio), que assume se o capitão cai ou foge (Políbio 6.24); sem os dois, a companhia segue a última ordem. Um general por lado, homem de verdade, parado 30 m atrás do centro.
   - **2b. Ordens** (feita, ver `CLAUDE.md`): avançar, parar, recuar, girar a ala, alargar ou estreitar a frente, cerrar fileiras, perseguir ou não. Exige que cada homem saiba o seu lugar na formação (em relação ao capitão), não só uma velocidade.
   - **2c. Viagem** (feita, ver `CLAUDE.md`): corneta (som a 343 m/s, abafado pelo barulho da luta), bandeira (linha de visada, poeira), mensageiro (corre, desvia da luta, pode morrer), voz do capitão (alcance curto); quem não ouve faz o que os vizinhos fazem. Alcances e velocidades das fontes, antes do código.
   - **2d. Obediência** (feita): cumprir conforme disciplina, medo e confiança no capitão.
   - **2e. Jogo** (feita): escolher uma companhia, dar a ordem, ver a ordem viajar; tempo 1×, 2× e 4×.
   - **2f. Testes** (feita, ver `CLAUDE.md`): tempo de chegada por distância e meio, fração que cumpre, giro da ala por ordem (envolvimento), perseguição contida por ordem, custo.
3. Companhia e a troca de degrau.
4. Pessoal. Referência: regras e medidas de `proto3d/PLANO.md` do hoste (corpo físico, feridas, dor, sangue, armas). Rapier, usado no hoste em JS, é originalmente Rust.
5. Memória, trauma e o depois da batalha.

## Referências do hoste
- `CLAUDE.md` do hoste: regras de economia (já trazidas para o `CLAUDE.md` daqui).
- `proto3d/PLANO.md` do hoste: corpo, limites articulares, força, sangue, decisões; etapas 15 (comparação entre escalas) e 24 (medição de 100 a 20 mil) ficaram abertas.
