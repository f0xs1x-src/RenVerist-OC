[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | **Português (BR)** | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Funcionamento interno do módulo

O conteúdo do módulo KernelSU. O `overclock_mt6789.ko` incluído é distribuído sem patch e recebe o patch no celular. Para o uso, veja o [README principal](../README_pt_BR.md).

## Estrutura

| Caminho | Função |
|---|---|
| `customize.sh` | Checagem do aparelho, patch do `.ko` e migração da configuração na instalação |
| `service.sh` | Carrega tudo na inicialização |
| `uninstall.sh` | Restaura o stock e limpa os arquivos do módulo |
| `scripts/apply_oc.sh` | Aplica o perfil de GPU/CPU |
| `scripts/restore_oc.sh` | Volta aos clocks stock |
| `system/bin/gpuvolt` | Calcula a tensão da GPU (compilado do Rust em `system/bin/src/gpuvolt` com Cargo) |
| `scripts/oc_lib.sh` | Variáveis e funções compartilhadas |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnóstico |
| `config/config.prop` | Ajustes de clock, tensão e boot |
| `config/device_profile.prop` | Modelos e versão da One UI permitidos |
| `config/extra_crcs.map` | CRCs reserva para símbolos que nenhum módulo do aparelho importa |
| `system/bin/kopatch` | Aplica patch nos CRCs e no `vermagic` |
| `system/bin/src/` | Código-fonte do `kopatch` e do `gpuvolt`, não distribuído |
| `webroot/` | WebUI compilada |
| `state/` | Estado de execução e logs |

## Instalação

1. Verifica o modelo e a versão principal da One UI. Se `EXPECTED_MODELS` estiver ausente ou vazio, o aparelho é rejeitado.
2. Coleta os CRCs dos símbolos em `/system_dlkm/lib/modules`, `/vendor/lib/modules` e `/vendor_dlkm/lib/modules`. O `extra_crcs.map` só preenche as lacunas.
3. Aplica o patch nos CRCs e reescreve o `vermagic` para bater com `uname -r`. A instalação para se algum símbolo não tiver CRC.
4. Trata builds antigas: descarrega se possível (senão pede reinício), desativa pastas de módulo duplicadas e remove cópias soltas.
5. Mantém suas escolhas do `config.prop` antigo (clocks, opções de boot, ajuste de tensão). Degraus e limites de segurança sempre vêm do arquivo novo.

## Boot

1. Verifica o aparelho de novo e refaz o patch se o kernel mudou.
2. Espera o Android e o `gpufreqv2`.
3. Carrega o módulo. Após duas falhas, desiste.
4. Executa `apply_oc.sh`, que só aplica se `AUTO_APPLY=1`.

Com `ADVANCED_PRESETS=0`, se a aplicação no boot encontrar um clock Advanced, usa um mais seguro. O arquivo de configuração não é alterado. Executar `gpu` ou `cpu` manualmente ignora esse recuo.

## Como a aplicação funciona

- O clock da GPU sobe em passos de 100 MHz e chega exatamente ao alvo.
- O clock da CPU sobe em passos de 50 MHz e chega exatamente ao alvo. Cada passo grava juntos o clock e a tensão do cluster pequeno, e depois desliga o gravador de tensão.
- Há tetos rígidos para a GPU e para os dois clusters da CPU.
- `applied_state` está ligado ao módulo carregado, então os mesmos valores não são gravados duas vezes.

## Uso manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilidade

Um CRC com patch não significa que os layouts das estruturas do kernel coincidam. Uma build de kernel diferente ainda pode travar o celular, então tenha um método de recuperação à mão.
