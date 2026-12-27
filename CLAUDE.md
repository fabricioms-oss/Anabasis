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
1. Exército, 20 mil com pressão e pânico. 1a base (feita) · 1b corpo e empurrão · 1c mente e pânico · 1d combate leve · 1e desenho · 1f bateria e medição.
2. Ordens que viajam pelo campo.
3. Companhia e a troca de degrau.
4. Pessoal (referência: `proto3d/PLANO.md` do hoste).
5. Memória, trauma e o depois da batalha.

## Estrutura
- `ficha/` — o homem fora da batalha (corpo, traços, equipamento). Salva e carrega em JSON com versão de formato. Fonte única das medidas do corpo para os três degraus.
- `sim/` — batalha sem gráfico. Passo fixo (`HZ`), semente, estado por grandeza (SoA), grade de vizinhos. Movimento da 1a é provisório.
- `bancada/` — sem tela, uma linha por medição. Sem argumentos: determinismo + 20 mil com 1, 4 e todos os núcleos.
- `jogo/` — janela wgpu (`anabasis.exe`). O título mostra a placa de vídeo.

Determinismo: cada homem calcula o próprio estado novo lendo só o passo anterior; vizinhos percorridos sempre na mesma ordem. Na simulação, nada de `ln`, `sin`, `exp` da biblioteca do sistema (diferem entre Windows e Linux): só + − × ÷ e raiz, ou o crate `libm`.

## Rodar
- Testes: `cargo test --release -p ficha -p sim`
- Bancada: `cargo run --release -p bancada -- --homens 20000 --passos 300 --nucleos 2`
- Gerar os .exe: aba Actions > windows > Run workflow (ou `gh workflow run windows.yml -R fabricioms-oss/Anabasis --ref main`). O GitHub compila no Windows com Rust 1.100.1 e roda os testes; os .exe ficam em Artifacts do run (zip, precisa estar logado). Releases só quando Fabricio criar a tag: a sessão na nuvem recebe 403 ao enviar tags.
- 1a: compilação no GitHub levou 3 min 12 s (primeira, sem cache); testes de determinismo passaram também no Windows.

PC de meta: i7-12700F (8 núcleos de desempenho + 4 de eficiência, 20 threads), 32 GB, AMD Radeon RX 7700 XT (Vulkan).

## Registro de medidas
- 1a, movimento provisório, 20 mil homens, 300 passos, semente 1415 (ms por passo, mediana / p95):
  - nuvem, 2 núcleos: 0,76 / 0,99. Só referência.
  - PC de meta: 1 núcleo 0,67 / 0,73; 4 núcleos 0,29 / 0,58; 20 núcleos 0,41 / 0,75. Com carga tão leve, 20 rende menos que 4 (custo de dividir o trabalho).
  - Impressão digital igual no Linux e no Windows (faddfc3137c7ea46): mesma semente, mesmo resultado nas duas máquinas.
- Próximo: 1b.

## Commits
Terminar a mensagem de commit com:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
