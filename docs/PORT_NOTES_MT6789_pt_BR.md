[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | **Português (BR)** | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notas técnicas: Samsung MT6789 (One UI 9 / Linux 6.12)

Este documento descreve o funcionamento interno. Para o uso, veja [`README_pt_BR.md`](README_pt_BR.md).

## Um único `.ko` para vários modelos

O mesmo `overclock_mt6789.ko` atende todos os modelos suportados porque é ajustado no próprio celular:

- Os drivers (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) são encontrados pelo nome do símbolo, não por endereços fixos.
- O `kopatch` reescreve o `vermagic` para bater com o `uname -r` do celular.
- Os CRCs vêm dos módulos do celular. O `config/extra_crcs.map` preenche as lacunas.
- Se ainda faltar um CRC, o patch falha em vez de pular a verificação.
- O módulo tem a tabela de versões básica e a estendida, então o `kopatch` informa cada símbolo importado duas vezes (67 símbolos, 134 entradas).

Pode variar por aparelho: tabelas DVFS/OPP, AVS, tabela de energia e política térmica. `patch_em_table()` só muda a frequência do estado mais alto (não `power`/`cost`) e não a restaura ao descarregar.

`config/Module.symvers` serve apenas para o modpost na compilação. Seus CRCs são substituídos na instalação.

## Verificando um aparelho novo

1. Execute `scripts/verify.sh`. `state/load.log` deve mostrar `re-patched OK` ou `module: loaded`.
2. Faça o dump de `cpu_lut_table`: `sw_freq(RAM)` e `hw_freq(MMIO)` devem estar `OK`.
3. Faça o dump de `gpu_signed_opp_table` para ver as tensões do próprio chip.
4. Com `AUTO_APPLY=0`, aplique um degrau manualmente observando o `dmesg` e a temperatura.

Os parâmetros ficam em `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- A linha 0 é ignorada porque um OC ativo a sobrescreve.
- O passo segue a curva do chip, com limite inferior e superior.
- O resultado é arredondado para cima no passo do PMIC (625 raw, 1 raw = 10 uV).
- Sem a tabela em tempo de execução, recorre ao snapshot stock contra as âncoras do vendor.

## CPU

`apply_oc.sh` aumenta o clock em degraus. Cada degrau grava o clock e a tensão do cluster pequeno em uma única atualização da LUT, e então o gravador é desligado.

- **Little:** a tensão vem das linhas 1 e 3 da LUT.
- **Big:** permanece na tensão stock. O `vproc12` é controlado por EEM/MCUPM, então o campo de tensão da LUT não faz nada ali.

## Limites conhecidos

- Não há interface `/dev/mem` nem EEM/phyvolt, então as tabelas USRAM/EEM e a tensão do cluster grande não podem ser ajustadas.
- A política térmica stock ainda pode reduzir o clock quando o celular esquenta.
- Não deixe `CPU_VOLT_WRITE_ENABLE=1` ligado. Gravações repetidas podem corromper a LUT até você desligar o aparelho por completo.
- O campo de tensão da LUT (bits 28:12) não foi verificado no código-fonte.

## Cluster preso abaixo do alvo

O cpufreq recalcula `policy->max` a partir das requisições de QoS. Uma requisição ainda no antigo topo stock pode segurar um cluster um degrau abaixo do clock de OC.

- O módulo só move requisições que ficaram no limite antigo. Suas próprias travas e os limites térmicos não são tocados.
- Desative com `CPU_GUARD_STALE_TOP=0`.
- O comportamento antigo que força `policy->max` é `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Se ambos parecerem normais e o cluster ainda cair, o limite está no firmware. Inclua no relato a saída de `cpu_limits` e `dmesg | grep overclock_mt6789`.

## Temproot

Uma reinicialização completa remove o root até você executar o temproot de novo. Um soft reboot (`/data/adb/ksud soft-reboot`) mantém o root e o OC ativo.
