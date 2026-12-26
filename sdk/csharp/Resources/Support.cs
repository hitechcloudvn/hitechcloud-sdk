using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Support : BaseResource
{
    public Support(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> TicketsAsync()
    {
        return await Http.GetAsync("/tickets");
    }

    public async Task<Dictionary<string, object?>> CreateTicketAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/tickets", data);
    }

    public async Task<Dictionary<string, object?>> TicketAsync(string number)
    {
        return await Http.GetAsync(string.Format("/tickets/{0}", number));
    }

    public async Task<Dictionary<string, object?>> ReplyTicketAsync(string number, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/tickets/{0}", number), data);
    }

    public async Task<Dictionary<string, object?>> TicketAttachmentAsync(string file)
    {
        return await Http.GetAsync(string.Format("/ticket/attachment/{0}", file));
    }

    public async Task<Dictionary<string, object?>> OpenTicketAsync(string number)
    {
        return await Http.PutAsync(string.Format("/tickets/{0}/open", number), null);
    }

    public async Task<Dictionary<string, object?>> CloseTicketAsync(string number)
    {
        return await Http.PutAsync(string.Format("/tickets/{0}/close", number), null);
    }

    public async Task<Dictionary<string, object?>> DepartmentsAsync()
    {
        return await Http.GetAsync("/ticket/departments");
    }

    public async Task<Dictionary<string, object?>> NewsAsync()
    {
        return await Http.GetAsync("/news");
    }

    public async Task<Dictionary<string, object?>> NewsItemAsync(int newsId)
    {
        return await Http.GetAsync(string.Format("/news/{0}", newsId));
    }

    public async Task<Dictionary<string, object?>> KnowledgebaseAsync()
    {
        return await Http.GetAsync("/knowledgebase");
    }

    public async Task<Dictionary<string, object?>> KnowledgebaseCategoryAsync(int categoryId)
    {
        return await Http.GetAsync(string.Format("/knowledgebase/{0}", categoryId));
    }

    public async Task<Dictionary<string, object?>> KnowledgebaseArticleAsync(int articleId)
    {
        return await Http.GetAsync(string.Format("/knowledgebase/article/{0}", articleId));
    }
}
