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

## Contradições (1, 2 e 5 decididas; 3 e 4 só se resolvem na etapa 4)
1. **Salto de degrau contra atraso das ordens.** Dar a ordem como general e saltar para o capitão que vai recebê-la permite cumpri-la antes do mensageiro chegar. Precisa de regra (ex.: ao saltar, só agir sobre o que aquele homem sabe). **Decidido (29/12/2026):** o jogador é sempre uma pessoa no campo; ao descer, vira aquele capitão e manda por voz só na companhia dele. Fica aceito, como concessão, que ele leva consigo o plano do general: pode estar em um lugar só, e as outras companhias continuam esperando o mensageiro.
2. **O que o general vê.** A câmera de exército mostra o estado real de 30 mil homens na hora, informação que o general não teria; isso esvazia mensageiros e bandeiras. Limitar ao que ele e os relatos alcançam, ou aceitar como concessão. **Decidido:** vê tudo, ao vivo, no zoom máximo. O realismo do comando fica no atraso, na perda e no erro das ordens.
3. **Leve igual ao completo, em média.** Não há com que comparar na etapa 1 (o completo só chega na 4), e com 20 mil não dá para rodar o completo. Saída: calibrar os dois contra dados reais e, na etapa 4, comparar os dois em batalhas pequenas. No hoste essa comparação (item 15 do `proto3d/PLANO.md`) nunca foi feita.
4. **Figurinhas "geradas do modelo 3D" antes do modelo existir.** Na etapa 1 são provisórias. As medidas do corpo ficam fixadas já na `ficha`, fonte única para os três degraus.
5. **"O tempo nunca para" vale para acelerar?** Batalhas reais duravam horas. Pergunta ao autor. **Decidido:** acelera até 4×, nunca pausa; no navegador, só 1×.

## Riscos (do mais grave ao menos grave)
1. **Pressão que não chega à frente.** Problema aberto do hoste em Azincourt. Causas prováveis: a força anda um homem por iteração do cálculo (o hoste usa passo de 1/15 s), e as fileiras de trás param no lugar da formação em vez de empurrar. Resposta: massa e rigidez reais, passos internos curtos, fileiras de trás empurrando por urgência individual. Primeiro teste da 1b. **Resolvido na 1b.1:** a força chega inteira à frente em todas as profundidades testadas (ver `CLAUDE.md`).
2. **Resultado mudar com a máquina.** Regra do determinismo no `CLAUDE.md`. Já conferido na 1a: mesma impressão digital no Linux e no Windows, com 1, 2 e 8 núcleos.
3. **Medir só vale no PC de meta.** A nuvem tem 2 núcleos e nenhuma placa de vídeo.
4. **Os degraus rodam juntos.** No degrau 3, os 20 mil continuam no modelo leve, mais a companhia e os corpos completos. A etapa 1 não pode usar a CPU inteira. Medido no PC de meta: na luta longa, com 4 núcleos, o pior p95 até o 3º minuto usa 43% do passo (antes do corte de custo dos caídos).
5. **Fronteira entre modelos.** Homem completo empurrando e golpeando homem leve. O estado leve guarda desde já a ação (guarda, golpe, recuperação, caído, rastejando), a ferida por região do corpo e o rumo, para o corpo completo retomar sem salto. (Rastejar já existe na simulação leve.)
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
- **1c. Mente e pânico** (feita, menos confiança e grito; ver `CLAUDE.md` e Pendências). Medo, cansaço, dor, disciplina, coragem, laços com vizinhos e confiança (traços estáveis na `ficha`, estado do momento na `sim`). Percepção local: vizinho caindo ou fugindo, inimigo no flanco, grito. Fugir é decisão de cada um. Teste: a fuga começa num ponto e se espalha sem regra geral; com disciplina alta, se espalha menos.
- **1d. Combate leve** (feita, ver `CLAUDE.md`). A arma precisa de setor livre e pode acertar amigo. Ferida por região do corpo, no mesmo formato que o degrau 3 vai usar. Tabela arma × armadura provisória, marcada como estimativa até a etapa 4. Ação de cada homem guardada (risco 5).
- **1e. Desenho** (feita antes da 1c e da 1d, a pedido do Fabricio, para ver o que existe; também no navegador). 30 mil silhuetas planas provisórias, zoom contínuo, cor por lado, camadas de diagnóstico (pressão e medo). Passo da simulação independente do quadro. Primeira versão para assistir; sem ordens do jogador.
- **1f. Bateria e medição** (feita, ver `CLAUDE.md`; das cinco correções propostas lá, pulsos, perseguição e envolvimento entraram, a debandada local só precisou de teste e o custo do corpo foi avaliado e não feito). Falta o p95 dos quadros no PC de meta.
  - exércitos iguais ≈ 50/50 em várias sementes;
  - coluna funda contra rasa, e o inverso (sem profundidade o resultado tem que mudar);
  - pânico emergente;
  - determinismo;
  - bancada com 5, 10, 20 e 30 mil: ms por passo (mediana e p95) por sistema, memória; quadros por segundo p95 no jogo. Rodado pelo Fabricio no PC de meta.

## Etapas seguintes
2. Ordens que viajam pelo campo (trombeta, bandeira, mensageiro, voz).
   - **2a. Cadeia de comando** (feita, ver `CLAUDE.md`): companhias de 10 filas com capitão (frente, ponta direita) e segundo (última fileira, ponta esquerda, como o optio), que assume se o capitão cai ou foge (Políbio 6.24); sem os dois, a companhia segue a última ordem. Um general por lado, homem de verdade, parado 30 m atrás do centro.
   - **2b. Ordens** (feita, ver `CLAUDE.md`): avançar, parar, recuar, girar a ala, alargar ou estreitar a frente, cerrar fileiras, perseguir ou não. Exige que cada homem saiba o seu lugar na formação (em relação ao capitão), não só uma velocidade.
   - **2c. Viagem** (feita: corneta, mensageiro, voz, corneteiro e estandarte por companhia; faltam a poeira e o mensageiro desviar da luta; ver `CLAUDE.md`): corneta (som a 343 m/s, abafado pelo barulho da luta), bandeira (linha de visada, poeira), mensageiro (corre, desvia da luta, pode morrer), voz do capitão (alcance curto); quem não ouve faz o que os vizinhos fazem. Alcances e velocidades das fontes, antes do código.
   - **2d. Obediência** (feita com disciplina e medo; falta a confiança): cumprir conforme disciplina, medo e confiança no capitão.
   - **2e. Jogo** (feita; Fabricio jogou em 01/01/2027): escolher uma companhia, dar a ordem, ver a ordem viajar; tempo 1×, 2× e 4×.
   - **2f. Testes** (feita, ver `CLAUDE.md`): tempo de chegada por distância e meio, fração que cumpre, giro da ala por ordem (envolvimento), perseguição contida por ordem, custo.
3. Companhia e a troca de degrau.
4. Pessoal. Referência: regras e medidas de `proto3d/PLANO.md` do hoste (corpo físico, feridas, dor, sangue, armas). Rapier, usado no hoste em JS, é originalmente Rust.
5. Memória, trauma e o depois da batalha.

## Régua de toda ideia (Fabricio, 30/12/2026)
Voltar sempre à Visão, no alto deste arquivo. Uma ideia entra se funciona nos três degraus e nasce de cada homem. Se só funciona vista de cima, é Total War, não o Anabasis.
- Estilo de jogo do degrau exército: Total War Rome 2, Europa Barbarorum e Divide et Impera (formações, reserva, troca de linhas, ritmo lento, tropa com identidade).
- As mecânicas valem para qualquer época. Fundo, vãos, linhas e equipamento são dados do cenário (`sim/src/cenario.rs`); corpo e mente são os mesmos.
- Primeiro cenário: Segunda Guerra Púnica, Roma contra Cartago.

## Como uma entrega é conferida
Antes de programar, escrever o que deve aparecer na tela. Antes de entregar, abrir o jogo (`ferramentas/ver.sh`), olhar de longe e de perto e comparar. Quem revisa não é quem programou. O que parecer errado na tela trava a entrega, mesmo com os testes passando. A entrega começa pelo que ainda está errado.

### Erros que passaram
- 01/01/2027: a troca de linhas foi aprovada com um terço da frente; na batalha inteira só metade trocou, e quem achou foi o Fabricio. Regra: conferir sempre com a batalha inteira, e não calar aviso de falha sem pôr outro sinal no lugar.
- 31/12/2026: resultado de 4 sementes tratado como prova de que a troca decidia a batalha; com 36 partidas o efeito é pequeno.
- 30/12/2026: a cena de medição (bloco de 200 × 50) virou a partida sem ninguém decidir; aparecia em todas as imagens e só o Fabricio apontou. Causa: conferir testes e documentos, não a tela.
- 31/12/2026: o general do jogador deslizava para fora do campo quando um fugitivo esbarrava nele; nenhum teste olhava para ele. Achado ao medir o tamanho do campo.

## Caminho
1. **Primeiro cenário, só infantaria** (em andamento, aprovado em 31/12/2026). Deve aparecer:
   - de longe: romanos em três linhas de manípulos com vãos; africanos em linha contínua com reserva; nenhum bloco único;
   - de perto: homens com corpo, escudo e arma de cada tropa; quem espera muda de perna, desalinha, olha em volta, chega perto ou se afasta conforme o medo; ferido manca e, sem a perna, rasteja;
   - no comando: trocar a linha da frente pela de trás, por ordem que viaja e pode falhar.
2. Mouse: escolher várias companhias e arrastar no chão onde e com que frente formar; posicionar antes da batalha.
3. Cavalaria, tropa leve e dardos; gauleses e iberos.
4. Etapa 3 da Visão: descer para o capitão.
5. Etapa 4: descer para o soldado, corpo completo, 3D.
6. Etapa 5: memória, trauma e o depois da batalha.
7. Outras épocas como dados.

## Pendências
Lista única, na ordem das etapas. Item feito sai daqui. Estar aqui não autoriza fazer: o "sim" é do Fabricio.

**Primeiro cenário**
- Depois da troca a linha fecha cerca de 80%, não inteira (antes do toque, 89%): sobram vãos de 8 a 11 m. Um ou outro manípulo de hastati ainda se funde com o de triários atrás dele.
- A ponta direita é contornada: africanos descem por fora e chegam aos triários.
- Homens apertados onde a linha é empurrada e pequenos grupos soltos atrás dela.
- Equilíbrio: Cartago é favorita (10 manípulos: Roma vence 2 de 12 sem ordem, 5 de 12 com duas trocas). Decidir com o Fabricio depois que ele jogar.
- Troca tardia (aos 5 min): a linha fecha de 73 a 84%; nas pontas, manípulos tortos; cerca de 1 manípulo de hastati por partida ouve e não recua.
- Um segundo L, passado 1 min, traz de volta a linha descansada mais próxima, mesmo que já tenha lutado (os hastati), e não os triários. Confirmar com o Fabricio.
- Engasgos no PC de meta (p95 de 80 ms aos 376 s): ler a linha 'pior' do painel e corrigir; depois tirar as duas linhas de desempenho.
- Efetivos históricos: o Fabricio quer o mesmo número e os mesmos tipos de tropa das batalhas reais (01/01/2027). Proposta à espera do sim: Trébia, cerca de 78 mil homens (Roma 16 mil romanos, 20 mil aliados e 4 mil cavaleiros; Cartago 20 mil de linha, 8 mil leves, 10 mil cavaleiros e cerca de 30 elefantes; Políbio 3.72). Pede cavalaria, tropa leve, elefantes, aliados, gauleses e iberos, e o passo pelo menos 2 vezes mais rápido (estimativa linear: 47 ms, limite de 33).
- Medir a partida inteira (30 manípulos) até a derrota.
- O mancar quase não se vê de cima.

**Etapa 1**
1. 1f: medir no PC de meta o p95 dos quadros do `anabasis.exe` na luta (aparece no painel da janela) e repetir `bancada.exe --luta` com tudo fechado.
2. 1f: exércitos iguais ≈ 50/50. A bateria neutra depois da 2d quebra nas 8 sementes, mas o registro não diz quantas cada lado venceu.
3. 1b: segunda fonte para velocidade × densidade (só Weidmann foi comparado; falta a turbulência de multidão de Helbing) e registro da densidade máxima.
4. Número de soldados ajustável para PCs mais fracos (instruções do projeto): hoje são cerca de 18 mil fixos no jogo.

**Etapa 2**
5. 2e: o painel não mostra que L age na linha toda e 1 a 9 na escolha; avisos citam números de companhia que não existem no campo (resolver com o mouse).
6. 2b: girar uma companhia encaixada na linha a desmancha. 1c: o vencido morre pouco na fuga e muitos caídos sufocam na luta longa.
7. 2c: erro das ordens (decidido: atraso, perda e erro). Atraso e perda existem; nenhuma ordem se distorce no caminho.
8. 2a: general morto. Pela visão, assume o maior posto vivo depois que a notícia corre; hoje ninguém mais manda ordens daquele lado.
9. 2a: o general vermelho só usa a reserva para o buraco bem à frente dela, não recua nem responde a um flanco atacado; quando um general morre, ninguém assume.
10. 2d: confiança no capitão e no general (vem da 1c) e o grito na percepção.
11. 2c: mensageiro com corpo e que desvie da luta; elmo atrapalhando ouvir.
12. 2c: poeira escondendo o estandarte; perder o estandarte abalar a companhia. 2f: giro de ala por ordem com mais sementes (com 2, uma vitória e uma derrota).
13. 2e: tempo 4× na luta longa não medido. Estimativa pelas medidas de 4 núcleos: não acompanha (4 passos de 12 a 14 ms em 33 ms, antes do corte de custo dos caídos).

**Etapa 3**
14. Plano detalhado da etapa, que ainda não existe: descer para o capitão, voz como único meio dele, ordens do general ainda viajando, outros comandantes seguindo a última ordem conforme o temperamento.

**Etapa 4**
15. Escudo e lança como corpos, de que depende também a ordem de empurrar em massa (hoje o escudo é só um fator de defesa e a estocada não empurra). Enquanto isso, a lança dos de trás passa por cima do companheiro e homens ficam em pé sobre caídos.
16. Comparar o cálculo leve com o completo em batalhas pequenas (contradição 3).
17. Figurinhas geradas do modelo 3D no lugar das silhuetas (contradição 4).


## Referências do hoste
- `CLAUDE.md` do hoste: regras de economia (já trazidas para o `CLAUDE.md` daqui).
- `proto3d/PLANO.md` do hoste: corpo, limites articulares, força, sangue, decisões; etapas 15 (comparação entre escalas) e 24 (medição de 100 a 20 mil) ficaram abertas.
