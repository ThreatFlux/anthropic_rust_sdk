//! Token Usage Tracker - Track your Anthropic API token usage
//!
//! This example demonstrates how to track token usage across multiple API calls
//! and calculate costs based on current pricing.
//!
//! Run with: ANTHROPIC_API_KEY=your_key cargo run --example token_usage_tracker

use futures::StreamExt;
use jiff::Timestamp;
use std::collections::BTreeMap;
use std::error::Error;
use threatflux_anthropic_sdk::{
    builders::MessageBuilder, config::models, models::message::StreamEvent, AnthropicError, Client,
    MessageStream, OutputTokensDetails, Usage,
};

/// Model, input price and output price per million tokens (list prices checked
/// 2026-12-31 at https://platform.claude.com/docs/en/about-claude/pricing)
const PRICES: [(&str, f64, f64); 8] = [
    (models::HAIKU_5_5, 0.10, 0.50),
    (models::SONNET_5_6, 2.0, 10.0),
    (models::OPUS_5_6, 4.0, 20.0),
    // Older models kept for compatibility
    (models::SONNET_5_5, 2.0, 10.0),
    (models::OPUS_5_5, 4.0, 20.0),
    (models::HAIKU_4_5, 1.0, 5.0),
    (models::SONNET_4_6, 3.0, 15.0),
    (models::OPUS_4_8, 5.0, 25.0),
];

/// Token pricing per million tokens
#[derive(Debug, Clone, Copy)]
struct ModelPricing {
    input_per_million: f64,
    output_per_million: f64,
    /// How many times these prices a call with a prompt over 100K tokens costs
    long_prompt_factor: f64,
}

impl ModelPricing {
    /// The price of a model, or an error that names a model without one.
    fn of(model: &str) -> Result<Self, String> {
        let (_, input, output) = PRICES
            .into_iter()
            .find(|(name, ..)| *name == model)
            .ok_or_else(|| format!("No price for {model}: add it to PRICES to track its cost"))?;
        Ok(Self {
            input_per_million: input,
            output_per_million: output,
            long_prompt_factor: if model == models::HAIKU_5_5 { 5.0 } else { 1.0 },
        })
    }

    /// The cost of one call.
    fn calculate_cost(&self, input_tokens: u64, output_tokens: u64) -> f64 {
        let input_cost = (input_tokens as f64 / 1_000_000.0) * self.input_per_million;
        let output_cost = (output_tokens as f64 / 1_000_000.0) * self.output_per_million;
        let factor = if input_tokens > 100_000 {
            self.long_prompt_factor
        } else {
            1.0
        };
        (input_cost + output_cost) * factor
    }
}

/// What the calls to one model used and cost
#[derive(Debug, Default)]
struct ModelUsage {
    input: u64,
    output: u64,
    cost: f64,
}

/// Token usage tracker. It leaves out cached prompt tokens, which have prices of
/// their own; no request here uses the cache.
#[derive(Debug, Default)]
struct TokenUsageTracker {
    total_input_tokens: u64,
    total_output_tokens: u64,
    total_thinking_tokens: u64, // a part of the output tokens
    model_usage: BTreeMap<String, ModelUsage>,
    api_calls: u32,
    simulated_cost: Option<f64>, // a part of the total cost
    start_time: Option<Timestamp>,
}

/// Models that the comparison calls.
const COMPARED_MODELS: [&str; 2] = [models::HAIKU_5_5, models::SONNET_5_6];

impl TokenUsageTracker {
    fn new() -> Self {
        Self {
            start_time: Some(Timestamp::now()),
            ..Default::default()
        }
    }

    /// Record one call and return its cost. Get the model's price before the
    /// call, so that a missing price can't lose a response that was paid for.
    fn track_usage(&mut self, model: &str, pricing: ModelPricing, usage: &Usage) -> f64 {
        let input = u64::from(usage.input_tokens);
        let output = u64::from(usage.output_tokens);
        let cost = pricing.calculate_cost(input, output);
        self.total_input_tokens += input;
        self.total_output_tokens += output;
        if let Some(details) = &usage.output_tokens_details {
            self.total_thinking_tokens += u64::from(details.thinking_tokens);
        }
        self.api_calls += 1;

        let entry = self.model_usage.entry(model.to_string()).or_default();
        entry.input += input;
        entry.output += output;
        entry.cost += cost;
        cost
    }

    /// Record the one call that this example makes up.
    fn track_simulated(&mut self, model: &str, pricing: ModelPricing, usage: &Usage) {
        self.simulated_cost = Some(self.track_usage(model, pricing, usage));
    }

    /// Say when a figure isn't all real usage.
    fn simulated_note(&self) -> &'static str {
        match self.simulated_cost {
            Some(_) => " (1 of them simulated)",
            None => "",
        }
    }

    /// All tokens. The output tokens already include the thinking.
    fn total_tokens(&self) -> u64 {
        self.total_input_tokens + self.total_output_tokens
    }

    /// Average tokens and cost of a call.
    fn average_per_call(&self) -> (u64, f64) {
        let calls = self.api_calls.max(1);
        (
            self.total_tokens() / u64::from(calls),
            self.calculate_total_cost() / f64::from(calls),
        )
    }

    fn calculate_total_cost(&self) -> f64 {
        self.model_usage.values().map(|usage| usage.cost).sum()
    }

    fn print_summary(&self) {
        println!("\n📊 Token Usage Summary");
        println!("{}", "=".repeat(60));

        if let Some(start_time) = self.start_time {
            let duration = Timestamp::now().duration_since(start_time);
            println!("📅 Session Duration: {} minutes", duration.as_secs() / 60);
        }

        println!(
            "🔢 Total API Calls: {}{}",
            self.api_calls,
            self.simulated_note()
        );
        println!("\n📈 Token Usage:");
        println!("   Input Tokens:    {:>10} tokens", self.total_input_tokens);
        println!(
            "   Output Tokens:   {:>10} tokens",
            self.total_output_tokens
        );
        if self.total_thinking_tokens > 0 {
            println!(
                "     of these, thinking: {:>5} tokens",
                self.total_thinking_tokens
            );
        }
        println!("   Total Tokens:    {:>10} tokens", self.total_tokens());

        println!("\n🤖 Usage by Model:");
        for (model, usage) in &self.model_usage {
            println!("   {}:", model);
            println!("      Input:  {:>8} tokens", usage.input);
            println!("      Output: {:>8} tokens", usage.output);
            println!("      Cost:   ${:.6}", usage.cost);
        }

        println!(
            "\n💰 Total Estimated Cost: ${:.6}",
            self.calculate_total_cost()
        );
        if let Some(cost) = self.simulated_cost {
            println!("   of this, the simulated call: ${cost:.6}");
        }
        println!("{}", "=".repeat(60));
    }
}

const SIMULATED_THINKING: u32 = 5_000;

/// The usage of a call that thinks for 5,000 tokens and answers in 200. The API
/// counts and bills both as output.
fn simulated_thinking() -> Usage {
    Usage {
        input_tokens: 50,
        output_tokens: SIMULATED_THINKING + 200,
        output_tokens_details: Some(OutputTokensDetails {
            thinking_tokens: SIMULATED_THINKING,
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Print a streamed response, and count it only when it is complete.
async fn track_stream(
    stream: MessageStream,
    pricing: ModelPricing,
    tracker: &mut TokenUsageTracker,
) {
    print!("Response: ");
    match print_stream(stream).await {
        Ok(usage) => {
            println!("\n");
            println!(
                "Stream tokens: {} in, {} out",
                usage.input_tokens, usage.output_tokens
            );
            tracker.track_usage(models::HAIKU_5_5, pricing, &usage);
        }
        Err(e) => {
            println!("\n");
            println!("{e}");
            println!("The response is incomplete, so the totals leave it out.");
        }
    }
}

/// Print the text of a response and return its usage.
async fn print_stream(mut stream: MessageStream) -> Result<Usage, AnthropicError> {
    let mut total = Usage::default();
    while let Some(event) = stream.next().await {
        match event? {
            StreamEvent::MessageStart { message } => {
                total = message.usage;
            }
            StreamEvent::ContentBlockDelta { delta, .. } => {
                if let Some(text) = delta.text {
                    print!("{}", text);
                }
            }
            StreamEvent::MessageDelta { usage, .. } => {
                // Keeps the counts that the update leaves out.
                usage.apply(&mut total);
            }
            StreamEvent::Error { error } => {
                let error = error.get("error").unwrap_or_default();
                return Err(AnthropicError::stream(format!(
                    "{} ({})",
                    error["message"].as_str().unwrap_or("unknown"),
                    error["type"].as_str().unwrap_or("unknown")
                )));
            }
            StreamEvent::MessageStop => return Ok(total),
            _ => {}
        }
    }
    Err(AnthropicError::stream(
        "The stream closed before the response was complete",
    ))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("🔍 Anthropic Token Usage Tracker\n");

    // Initialize client
    let client = Client::from_env()?;
    let mut tracker = TokenUsageTracker::new();
    let haiku_pricing = ModelPricing::of(models::HAIKU_5_5)?;

    // Example 1: Track basic message usage
    println!("📝 Test 1: Basic Message with Haiku 5.5");
    let request = MessageBuilder::new()
        .model(models::HAIKU_5_5)
        .max_tokens(100)
        .user("Write a haiku about API tokens.")
        .build();

    match client.messages().create(request, None).await {
        Ok(response) => {
            println!("Response: {}", response.text());
            println!(
                "Tokens: {} in, {} out",
                response.usage.input_tokens, response.usage.output_tokens
            );

            tracker.track_usage(models::HAIKU_5_5, haiku_pricing, &response.usage);
        }
        Err(e) => println!("Error: {}", e),
    }

    // Example 2: Track streaming usage
    println!("\n📝 Test 2: Streaming with Token Tracking");
    let request = MessageBuilder::new()
        .model(models::HAIKU_5_5)
        .max_tokens(150)
        .stream()
        .user("List 5 ways to optimize API token usage.")
        .build();

    match client.messages().create_stream(request, None).await {
        Ok(stream) => track_stream(stream, haiku_pricing, &mut tracker).await,
        Err(e) => println!("Stream error: {}", e),
    }

    // Example 3: Count tokens before sending
    println!("\n📝 Test 3: Pre-count Tokens to Optimize Costs");
    let test_message = "This is a test message to demonstrate token counting. \
                        We can count tokens before sending the actual request to estimate costs.";

    match client
        .messages()
        .count_tokens_simple(models::HAIKU_5_5, test_message, None)
        .await
    {
        Ok(count) => {
            println!("Message: \"{}...\"", &test_message[..50]);
            println!("Would use {} input tokens", count.input_tokens);

            // Assume 100 output
            let estimated_cost = haiku_pricing.calculate_cost(count.input_tokens.into(), 100);
            println!(
                "Estimated cost: ${:.6} (assuming 100 output tokens)",
                estimated_cost
            );
        }
        Err(e) => println!("Token counting error: {}", e),
    }

    // Example 4: Compare token usage across models
    println!("\n📝 Test 4: Compare Token Usage Across Models");
    let test_prompt = "Explain quantum computing in one sentence.";

    for model in COMPARED_MODELS {
        println!("\nTesting {}", model);
        let pricing = ModelPricing::of(model)?;

        // Count tokens
        match client
            .messages()
            .count_tokens_simple(model, test_prompt, None)
            .await
        {
            Ok(count) => {
                println!("  Input tokens: {}", count.input_tokens);

                // Actually run the request
                let request = MessageBuilder::new()
                    .model(model)
                    .max_tokens(100)
                    .user(test_prompt)
                    .build();

                match client.messages().create(request, None).await {
                    Ok(response) => {
                        println!("  Output tokens: {}", response.usage.output_tokens);
                        println!(
                            "  Total tokens: {}",
                            response.usage.input_tokens + response.usage.output_tokens
                        );

                        tracker.track_usage(model, pricing, &response.usage);
                    }
                    Err(e) => println!("  Error: {}", e),
                }
            }
            Err(e) => println!("  Token counting error: {}", e),
        }

        // Small delay between requests
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    // Example 5: Simulate thinking tokens (mock calculation)
    println!("\n📝 Test 5: Simulated Thinking Tokens");
    println!("Note: This is a simulation showing how thinking tokens would be tracked");

    let usage = simulated_thinking();
    println!("Simulated Opus 5.6 usage:");
    println!("  Input tokens: {}", usage.input_tokens);
    println!("  Output tokens: {}", usage.output_tokens);
    println!("    of these, thinking: {SIMULATED_THINKING}");

    tracker.track_simulated(
        models::OPUS_5_6,
        ModelPricing::of(models::OPUS_5_6)?,
        &usage,
    );

    // Print final summary
    tracker.print_summary();

    // Example: Calculate daily/monthly projections
    println!("\n📈 Usage Projections");
    println!("{}", "-".repeat(40));
    if tracker.simulated_cost.is_some() {
        println!("These figures include the simulated call.");
    }

    let (tokens_per_call, cost_per_call) = tracker.average_per_call();
    println!("Average tokens per call: {}", tokens_per_call);
    println!("Average cost per call: ${:.6}", cost_per_call);

    // Projections (assuming similar usage patterns)
    let calls_per_day = 100;
    let daily_cost = cost_per_call * calls_per_day as f64;
    let monthly_cost = daily_cost * 30.0;

    println!("\nProjected costs:");
    println!("  {} calls/day: ${:.2}/day", calls_per_day, daily_cost);
    println!("  Monthly (30 days): ${:.2}", monthly_cost);
    println!("  Yearly: ${:.2}", monthly_cost * 12.0);

    // Optimization tips
    println!("\n💡 Token Optimization Tips:");
    println!("1. Use Haiku 5.5 for simple tasks (lowest cost)");
    println!("2. Pre-count tokens for expensive models");
    println!("3. Use batch API for 50% cost savings on bulk operations");
    println!("4. Implement prompt caching for repeated contexts");
    println!("5. Set appropriate max_tokens limits");
    println!("6. Use streaming to show progress without waiting");

    Ok(())
}

/// Helper function to track token usage across a session
pub struct SessionTracker {
    client: Client,
    tracker: TokenUsageTracker,
}

impl SessionTracker {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            tracker: TokenUsageTracker::new(),
        }
    }

    /// Send a message and track its cost. A model without a price is an error,
    /// and nothing is sent.
    pub async fn send_message(
        &mut self,
        model: &str,
        message: &str,
        max_tokens: u32,
    ) -> Result<String, Box<dyn Error>> {
        let pricing = ModelPricing::of(model)?;
        let request = MessageBuilder::new()
            .model(model)
            .max_tokens(max_tokens)
            .user(message)
            .build();

        let response = self.client.messages().create(request, None).await?;

        self.tracker.track_usage(model, pricing, &response.usage);

        Ok(response.text())
    }

    pub fn get_total_tokens(&self) -> u64 {
        self.tracker.total_tokens()
    }

    pub fn get_total_cost(&self) -> f64 {
        self.tracker.calculate_total_cost()
    }

    pub fn print_session_summary(&self) {
        self.tracker.print_summary();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use threatflux_anthropic_sdk::Config;
    use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

    fn price(model: &str) -> ModelPricing {
        ModelPricing::of(model).unwrap()
    }

    fn counted(tracker: &TokenUsageTracker) -> (u64, u64) {
        let usage = &tracker.model_usage[models::HAIKU_5_5];
        (usage.input, usage.output)
    }

    /// Track one streamed response that ends with the given events.
    async fn track(end: &[serde_json::Value]) -> TokenUsageTracker {
        let start = [
            json!({"type": "message_start", "message": {
                "id": "msg_1", "type": "message", "role": "assistant", "content": [],
                "model": models::HAIKU_5_5, "stop_reason": null, "stop_sequence": null,
                "usage": {"input_tokens": 18, "output_tokens": 1}}}),
            json!({"type": "content_block_start", "index": 0,
                "content_block": {"type": "text", "text": ""}}),
            json!({"type": "content_block_delta", "index": 0,
                "delta": {"type": "text_delta", "text": "Trim prompts"}}),
        ];
        let body: String = start
            .iter()
            .chain(end)
            .map(|event| {
                let name = event["type"].as_str().unwrap();
                format!("event: {name}\ndata: {event}\n\n")
            })
            .collect();
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
            .mount(&server)
            .await;
        let config = Config::new("sk-ant-test")
            .unwrap()
            .with_base_url(server.uri().parse().unwrap());
        let request = MessageBuilder::new().max_tokens(150).stream().user("Hi");
        let stream = Client::new(config)
            .messages()
            .create_stream(request.build(), None)
            .await
            .unwrap();
        let mut tracker = TokenUsageTracker::new();
        track_stream(stream, price(models::HAIKU_5_5), &mut tracker).await;
        tracker
    }

    #[tokio::test]
    async fn a_usage_update_replaces_only_the_counts_it_has() {
        for (usage, output) in [
            (json!({}), 1),
            (json!({"output_tokens": null}), 1),
            (json!({"output_tokens": 0}), 0),
            (json!({"output_tokens": 24}), 24),
        ] {
            let tracker = track(&[
                json!({"type": "content_block_stop", "index": 0}),
                json!({"type": "message_delta", "usage": usage,
                    "delta": {"stop_reason": "end_turn", "stop_sequence": null}}),
                json!({"type": "message_stop"}),
            ])
            .await;
            assert_eq!(counted(&tracker), (18, output), "{usage}");
        }
    }

    #[test]
    fn thinking_counts_once_as_output() {
        let mut tracker = TokenUsageTracker::new();
        let opus = price(models::OPUS_5_6);
        tracker.track_simulated(models::OPUS_5_6, opus, &simulated_thinking());
        assert_eq!(tracker.total_thinking_tokens, 5_000);
        assert_eq!(tracker.total_output_tokens, 5_200);
        assert_eq!(tracker.total_tokens(), 5_250);
        // 50 input tokens at $4 and 5,200 output tokens at $20 per million.
        assert!((tracker.calculate_total_cost() - 0.1042).abs() < 1e-9);

        assert_eq!(tracker.simulated_cost, Some(tracker.calculate_total_cost()));

        tracker.track_usage(models::OPUS_5_6, opus, &Usage::default());
        let (tokens, cost) = tracker.average_per_call();
        assert_eq!(tokens, 2_625);
        assert!((cost - 0.0521).abs() < 1e-9);
    }

    #[tokio::test]
    async fn only_a_complete_stream_counts() {
        let usage = json!({"type": "message_delta", "usage": {"output_tokens": 24},
            "delta": {"stop_reason": "end_turn", "stop_sequence": null}});
        let error = json!({"type": "error",
            "error": {"type": "overloaded_error", "message": "Overloaded"}});
        let whole = track(&[
            json!({"type": "content_block_stop", "index": 0}),
            usage.clone(),
            json!({"type": "message_stop"}),
        ])
        .await;
        assert_eq!(counted(&whole), (18, 24));
        for end in [vec![error.clone()], vec![usage, error], vec![]] {
            let tracker = track(&end).await;
            assert_eq!(tracker.api_calls, 0, "{end:?}");
            assert!(tracker.model_usage.is_empty(), "{end:?}");
        }
    }

    #[test]
    fn every_model_the_example_calls_has_a_price() {
        for model in COMPARED_MODELS.into_iter().chain([models::OPUS_5_6]) {
            assert!(price(model).calculate_cost(1_000, 1_000) > 0.0, "{model}");
        }
    }

    #[test]
    fn a_long_haiku_prompt_costs_more() {
        let haiku = price(models::HAIKU_5_5);
        assert!((haiku.calculate_cost(100_000, 1_000) - 0.0105).abs() < 1e-9);
        assert!((haiku.calculate_cost(100_001, 1_000) - 0.0525005).abs() < 1e-9);
        // The prices of the other models don't depend on the length.
        let sonnet = price(models::SONNET_5_6);
        assert!((sonnet.calculate_cost(200_000, 1_000) - 0.41).abs() < 1e-9);
    }

    #[tokio::test]
    async fn a_model_without_a_price_is_refused_before_the_call() {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "msg_1", "type": "message", "role": "assistant",
                "content": [{"type": "text", "text": "Hello"}],
                "model": models::SONNET_5_5, "stop_reason": "end_turn", "stop_sequence": null,
                "usage": {"input_tokens": 10, "output_tokens": 2}})))
            .mount(&server)
            .await;
        let config = Config::new("sk-ant-test")
            .unwrap()
            .with_base_url(server.uri().parse().unwrap());
        let mut session = SessionTracker::new(Client::new(config));

        let error = session
            .send_message("claude-unpriced", "Hi", 16)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("No price for claude-unpriced"), "{error}");
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(session.get_total_tokens(), 0);

        let text = session.send_message(models::SONNET_5_5, "Hi", 16).await;
        assert_eq!(text.unwrap(), "Hello");
        assert_eq!(session.get_total_tokens(), 12);
        assert!((session.get_total_cost() - 0.00004).abs() < 1e-9);
    }
}
