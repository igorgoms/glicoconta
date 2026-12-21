# GlicoConta — App Mobile em Rust (PWA) para Diabetes Tipo 1

Aplicativo mobile-first escrito em **Rust puro** (zero dependências externas) para contagem de carboidratos, registro de insulina **NPH** e **Regular**, e diário completo de glicemia — baseado no **Manual de Contagem de Carboidratos da Sociedade Brasileira de Diabetes (SBD, 2023)**.

## Funcionalidades

- **Perfil NPH pré-configurado** (editável na aba **Diário → Meu Perfil & Doses**):
  - **NPH Manhã:** `12 UI` (check-in rápido na tela inicial)
  - **NPH Noite:** `24 UI` (check-in rápido na tela inicial)
- **Insulina Regular:**
  - Registro antes das refeições com cálculo de **Bolus Alimentar** (`CHO ÷ Relação I:CHO`, padrão SBD `1 UI : 15 g`)
  - Cálculo de **Bolus de Correção** (`(Glicemia − Meta) ÷ Fator de Sensibilidade`) e referência da **Regra 1800** (pp. 37–38 do Manual SBD)
  - Botão de **ajuste rápido** para correções em qualquer horário
- **Registro de Glicemia em todos os momentos:**
  - Ao acordar
  - Antes e depois (2h) de café da manhã, almoço, lanche, jantar e ceia
  - Horas extras (com horário livre e observação)
- **Alerta e Protocolo de Hipoglicemia (pp. 40–41 do Manual SBD):**
  - Nível 1 (`≤ 70 mg/dL`): recomenda **15 g de CHO rápido** + timer interativo de **15 minutos**
  - Nível 2 (`< 54 mg/dL`): recomenda **30 g de CHO rápido** + timer interativo de **15 minutos**
- **Tabela de Alimentos SBD 2023** com busca sem acentos, filtros por categoria (incluindo Pizzas e Festas, Comida Japonesa e Árabe) e cadastro de alimentos personalizados
- **Calculadoras SBD integradas:**
  - **Regra de 3** (p. 26)
  - **Carboidratos Líquidos / Net Carbs** (pp. 42–45)
- **Tempo no Alvo (TIR)**, gráfico ilustrativo **Regular vs NPH** (p. 34) e **exportação CSV** para levar às consultas médicas (p. 39)
- **Persistência local automática** em `data/glicoconta.json`

## Como executar

```powershell
cargo run --release
```

Depois abra:
- No computador: `http://localhost:8080`
- No celular (mesma rede Wi-Fi): `http://<IP-DO-SEU-PC>:8080`
  - No Chrome (Android) ou Safari (iOS), toque em **"Adicionar à tela inicial"** para usar como app!

## Testes

```powershell
cargo test
```

## Aviso médico

Este aplicativo é apenas uma ferramenta de apoio para registro e contagem de carboidratos. **Nunca altere suas doses de insulina NPH ou Regular, relação I:CHO ou fator de sensibilidade sem orientação do seu médico ou nutricionista.**
