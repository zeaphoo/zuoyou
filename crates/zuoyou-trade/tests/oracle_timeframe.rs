//! 与 freqtrade 对齐的 **oracle 测试**：timeframe
//!
//! 夹具 `tests/fixtures/timeframe_ccxt.json` 由
//! `scripts/oracle/gen_timeframe_fixture.py` **执行 freqtrade 自己的代码**生成
//! （`freqtrade.exchange.exchange_utils_timeframe.timeframe_to_msecs` /
//! `timeframe_to_minutes`），不是复述规则。
//!
//! 本测试逐条比对两层行为：
//!
//! 1. **解析层**：`zuoyou_trade::util::datetime::timeframe_to_millis`
//!    ⇔ freqtrade `timeframe_to_msecs`
//! 2. **校验层**：`zuoyou_trade::util::datetime::is_supported_timeframe`
//!    ⇔ freqtrade `timeframe_to_minutes(tf) >= 1`
//!    （对应 `exchange/exchange.py:796-801` 的 "Timeframes < 1m are currently not supported"）
//!
//! 有意保留的差异只有 `KNOWN_DIVERGENCES` 中列出的 3 条，且每条都必须**确实仍然分歧**
//! ——否则测试失败，防止豁免清单腐烂。

use serde_json::Value;
use zuoyou_trade::util::datetime::{is_supported_timeframe, timeframe_to_millis};

const FIXTURE: &str = include_str!("fixtures/timeframe_ccxt.json");

/// 有意保留的差异：(输入, 原因)
///
/// **只有 1 条**。容易误解的两点已由期望模型覆盖，不算差异：
///
/// - `0m` / `-5m`：freqtrade 的 `timeframe_to_msecs` 确实会返回 0 / -300000，
///   但它的校验层随后以「<1m 不支持」拒绝。本项目在解析层就拒绝，
///   本测试的期望模型（`ms > 0` 才算有效时长）对两者给出同样的 `None`，
///   因此行为一致 → 不计入差异。
/// - `1s` / `30s`：解析层合法（freqtrade 也返回 1000 / 30000），
///   非法性只体现在**校验层**，由 `validate_layer_matches_freqtrade_oracle` 覆盖。
const KNOWN_DIVERGENCES: &[(&str, &str)] = &[(
    " 5m",
    "ccxt 用 JS parseInt，容忍前导空白；本项目严格解析。无合法配置会带空白",
)];

fn cases() -> Vec<Value> {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("夹具 JSON 解析失败");
    fixture["cases"]
        .as_array()
        .expect("夹具缺少 cases 数组")
        .clone()
}

fn is_known(input: &str) -> Option<&'static str> {
    KNOWN_DIVERGENCES
        .iter()
        .find(|(name, _)| *name == input)
        .map(|(_, reason)| *reason)
}

/// 解析层：与 freqtrade `timeframe_to_msecs` 逐条比对。
#[test]
fn parse_layer_matches_freqtrade_oracle() {
    let mut exact = 0usize;
    let mut diverged: Vec<String> = Vec::new();

    for case in cases() {
        let input = case["input"].as_str().expect("input 必须是字符串");
        let ft_msecs = case["ft_msecs"].as_i64();
        let ft_error = case["ft_error"].as_str();

        let actual = timeframe_to_millis(input);

        // freqtrade 的期望值：能解析且为正数 → Some(msecs)；否则 None
        let expected = match (ft_msecs, ft_error) {
            (Some(ms), None) if ms > 0 => Some(ms),
            _ => None,
        };

        if actual == expected {
            exact += 1;
            continue;
        }

        match is_known(input) {
            Some(reason) => {
                assert_eq!(
                    actual, None,
                    "输入 {input:?} 的预期分歧应表现为「拒绝」：{reason}"
                );
                assert_ne!(expected, None, "豁免项 {input:?} 已不再分歧，请从清单移除");
                diverged.push(input.to_string());
            }
            None => panic!(
                "timeframe 解析与 freqtrade 不一致：input={input:?} \
                 zuoyou={actual:?} freqtrade_msecs={ft_msecs:?} freqtrade_error={ft_error:?}\n\
                 若确为有意差异，请加入 KNOWN_DIVERGENCES 并写明原因"
            ),
        }
    }

    // 豁免清单不得腐烂：每条都必须真的分歧
    for (input, _) in KNOWN_DIVERGENCES {
        assert!(
            diverged.iter().any(|d| d == input),
            "豁免项 {input:?} 已不再分歧，请从 KNOWN_DIVERGENCES 移除"
        );
    }

    // 覆盖度保护：防止夹具被误改小
    assert!(
        exact >= 28,
        "精确比对的条数过少（{exact}），夹具可能被破坏"
    );
    println!("解析层：{exact} 条精确一致，{} 条为已知有意差异", diverged.len());
}

/// 校验层：与 freqtrade 的「<1m 不支持」规则逐条比对。
#[test]
fn validate_layer_matches_freqtrade_oracle() {
    let mut exact = 0usize;

    for case in cases() {
        let input = case["input"].as_str().expect("input 必须是字符串");
        let ft_ok = case["ft_min_duration_ok"]
            .as_bool()
            .expect("夹具缺少 ft_min_duration_ok");

        let actual_ok = is_supported_timeframe(input);

        if actual_ok == ft_ok {
            exact += 1;
            continue;
        }

        // 仅允许清单内的差异（" 5m"：freqtrade 解析为 5 分钟 → 校验通过；本项目拒绝）
        match is_known(input) {
            Some(reason) => {
                assert!(
                    ft_ok && !actual_ok,
                    "输入 {input:?} 的预期分歧方向不符：{reason}"
                );
            }
            None => panic!(
                "timeframe 校验与 freqtrade 不一致：input={input:?} \
                 zuoyou_min_duration_ok={actual_ok} freqtrade_min_duration_ok={ft_ok}"
            ),
        }
    }

    assert!(exact >= 30, "精确比对的条数过少（{exact}）");
    println!("校验层：{exact} 条精确一致");
}

/// 关键取值直接钉死（夹具之外的独立断言，防止夹具整体被替换后仍"通过"）
#[test]
fn key_values_are_pinned() {
    assert_eq!(timeframe_to_millis("1m"), Some(60_000));
    assert_eq!(timeframe_to_millis("5m"), Some(300_000));
    assert_eq!(timeframe_to_millis("1h"), Some(3_600_000));
    assert_eq!(timeframe_to_millis("1d"), Some(86_400_000));
    assert_eq!(timeframe_to_millis("1w"), Some(604_800_000));
    assert_eq!(timeframe_to_millis("1M"), Some(2_592_000_000)); // 月 = 30 天
    assert_eq!(timeframe_to_millis("1y"), Some(31_536_000_000)); // 年 = 365 天

    // ccxt 不支持 `t`（曾在本项目被误当作「分的别名」）
    assert_eq!(timeframe_to_millis("1t"), None);

    // 大小写敏感
    assert_eq!(timeframe_to_millis("1H"), None);
    assert_eq!(timeframe_to_millis("1D"), None);

    // 空串不得 panic（历史实现在此整数下溢）
    assert_eq!(timeframe_to_millis(""), None);
}
