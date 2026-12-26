package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class Partner extends BaseResource {

    public Partner(HttpClient http) {
        super(http);
    }

    /** Get partner info */
    public Map<String, Object> info() throws Exception {
        return http.get("/partner");
    }

    /** Apply */
    public Map<String, Object> apply(Map<String, Object> data) throws Exception {
        return http.post("/partner/apply", data);
    }

    /** Get tiers */
    public Map<String, Object> tiers() throws Exception {
        return http.get("/partner/tiers");
    }

    /** Get pricing */
    public Map<String, Object> pricing() throws Exception {
        return http.get("/partner/pricing");
    }

    /** Get customers */
    public Map<String, Object> customers() throws Exception {
        return http.get("/partner/customers");
    }

    /** Get earnings */
    public Map<String, Object> earnings() throws Exception {
        return http.get("/partner/earnings");
    }

    /** Get wallet */
    public Map<String, Object> wallet() throws Exception {
        return http.get("/partner/wallet");
    }

    /** Get payouts */
    public Map<String, Object> payouts() throws Exception {
        return http.get("/partner/payouts");
    }

    /** Request payout */
    public Map<String, Object> requestPayout(Map<String, Object> data) throws Exception {
        return http.post("/partner/payouts", data);
    }

    /** Get leads */
    public Map<String, Object> leads() throws Exception {
        return http.get("/partner/leads");
    }

    /** Create lead */
    public Map<String, Object> createLead(Map<String, Object> data) throws Exception {
        return http.post("/partner/leads", data);
    }

    /** Get referral */
    public Map<String, Object> referral() throws Exception {
        return http.get("/partner/referral");
    }

    /** Get rates */
    public Map<String, Object> rates() throws Exception {
        return http.get("/partner/rates");
    }

}
